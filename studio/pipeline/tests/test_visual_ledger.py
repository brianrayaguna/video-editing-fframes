#!/usr/bin/env python3
"""External-behavior tests for the per-Brand Visual Ledger schema, variety check, recording, and CLI."""

from __future__ import annotations

import json
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))


def _sample_entry(episode_id: str = "ep001-malacca", **overrides: object) -> dict:
    entry: dict = {
        "episode_id": episode_id,
        "released_at": "2026-12-01",
        "dominant_hex": "#1B2430",
        "accent_hex": "#E07A3F",
        "palette_family": "midnight-slate-amber",
        "visual_treatment": "3d-relief-bathymetry",
        "hook_mechanic": "zoom-reveal",
        "pacing_archetype": "brisk-explainer",
        "structural_motif": "map-journey",
    }
    entry.update(overrides)
    return entry


def _sample_blueprint(
    episode_id: str = "ep010-candidate",
    *,
    brand: str | None = "acme",
    visual_signature: dict | None = None,
    visual_variety_rationale: str | None = None,
) -> dict:
    bp: dict = {"episode_id": episode_id, "brand": brand}
    if visual_signature is not None:
        bp["visual_signature"] = visual_signature
    if visual_variety_rationale is not None:
        bp["visual_variety_rationale"] = visual_variety_rationale
    return bp


def _sample_signature(**overrides: object) -> dict:
    sig: dict = {
        "dominant_hex": "#F4EAD5",
        "accent_hex": "#2A6F97",
        "palette_family": "warm-parchment-cobalt",
        "visual_treatment": "paper-cutout-diorama",
        "hook_mechanic": "split-before-after",
        "pacing_archetype": "slow-build-reveal",
        "structural_motif": "timeline-scrubber",
    }
    sig.update(overrides)
    return sig


def _write_synthetic_brand(
    repo_root: Path,
    brand_id: str = "acme",
    *,
    variety: dict | None = None,
) -> Path:
    manifest: dict = {
        "$schema": "../../studio/schemas/brand.schema.json",
        "schema_version": 1,
        "brand_id": brand_id,
        "display_name": "Acme Channel",
        "status": "active",
        "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
        "audio": {"loudness_profile": "social_youtube"},
        "pacing": {"wpm_range": [140.0, 200.0]},
        "editorial": {"voice": "Evidence-first.", "anti_slop_rules": []},
        "variety": variety
        if variety is not None
        else {
            "ledger_enabled": True,
            "ledger_file": "visual_ledger.jsonl",
            "window_episodes": 5,
            "recency_decay": 0.75,
            "min_oklab_delta_e": 0.12,
            "max_window_similarity": 0.70,
            "max_facet_repeats": 2,
        },
    }
    brand_dir = repo_root / "brands" / brand_id
    brand_dir.mkdir(parents=True, exist_ok=True)
    path = brand_dir / "brand.json"
    path.write_text(json.dumps(manifest, indent=2), encoding="utf-8")
    return path


class VisualLedgerSchemaAndInitTests(unittest.TestCase):
    def test_visual_ledger_entry_schema_is_draft_2020_12_closed_and_geoverum_ledger_is_initialized(self) -> None:
        schema_path = REPO_ROOT / "studio" / "schemas" / "visual_ledger_entry.schema.json"
        self.assertTrue(schema_path.is_file(), f"Missing {schema_path}")

        schema = json.loads(schema_path.read_text(encoding="utf-8"))
        self.assertEqual(schema.get("$schema"), "https://json-schema.org/draft/2020-12/schema")
        self.assertIs(schema.get("additionalProperties"), False)

        expected_required = {
            "episode_id",
            "released_at",
            "dominant_hex",
            "accent_hex",
            "palette_family",
            "visual_treatment",
            "hook_mechanic",
            "pacing_archetype",
            "structural_motif",
        }
        self.assertEqual(set(schema.get("required", [])), expected_required)
        self.assertEqual(
            set(schema.get("properties", {}).keys()),
            expected_required | {"repetition_note"},
        )

        geoverum_ledger = REPO_ROOT / "brands" / "geoverum" / "visual_ledger.jsonl"
        self.assertTrue(geoverum_ledger.is_file(), f"Missing {geoverum_ledger}")
        self.assertEqual(geoverum_ledger.read_text(encoding="utf-8"), "")


class OklabPerceptualColorTests(unittest.TestCase):
    def test_hex_to_oklab_matches_ottosson_reference_vectors_and_distance_properties(self) -> None:
        from studio.pipeline.visual_ledger import hex_to_oklab, oklab_distance

        # Independent reference values from Ottosson (2020) / W3C CSS Color 4
        vectors = {
            "#000000": (0.0, 0.0, 0.0),
            "#FFFFFF": (1.0, 0.0, 0.0),
            "#FF0000": (0.627955, 0.224863, 0.125846),
            "#00FF00": (0.866440, -0.233887, 0.179498),
            "#0000FF": (0.452014, -0.032457, -0.311528),
        }
        for hex_color, (exp_l, exp_a, exp_b) in vectors.items():
            l_val, a_val, b_val = hex_to_oklab(hex_color)
            self.assertAlmostEqual(l_val, exp_l, places=5, msg=f"L mismatch for {hex_color}")
            self.assertAlmostEqual(a_val, exp_a, places=5, msg=f"a mismatch for {hex_color}")
            self.assertAlmostEqual(b_val, exp_b, places=5, msg=f"b mismatch for {hex_color}")

        # Lowercase hex accepted; identity & symmetry hold
        self.assertAlmostEqual(oklab_distance("#1b2430", "#1B2430"), 0.0, places=9)
        self.assertAlmostEqual(
            oklab_distance("#1B2430", "#F4EAD5"),
            oklab_distance("#F4EAD5", "#1B2430"),
            places=9,
        )
        # Black to white distance is 1.0 in Oklab
        self.assertAlmostEqual(oklab_distance("#000000", "#FFFFFF"), 1.0, places=5)
        # Two near-identical dark slates are well below 0.12; warm parchment is well above 0.25
        self.assertLess(oklab_distance("#1B2430", "#1F2937"), 0.05)
        self.assertGreater(oklab_distance("#1B2430", "#F4EAD5"), 0.50)

        for bad in ("1B2430", "#12345", "#1234567", "#GGGGGG", "", "#FFF"):
            with self.assertRaises(ValueError):
                hex_to_oklab(bad)


class RecordEpisodeTests(unittest.TestCase):
    def test_record_episode_validates_appends_compact_jsonl_and_rejects_duplicates(self) -> None:
        from studio.pipeline.visual_ledger import record_episode

        with tempfile.TemporaryDirectory() as td:
            ledger_path = Path(td) / "brands" / "acme" / "visual_ledger.jsonl"

            # First append creates parent dirs and writes one compact JSON line
            first = _sample_entry("ep001-malacca")
            recorded_first = record_episode(ledger_path, first)
            self.assertEqual(recorded_first["episode_id"], "ep001-malacca")
            raw_lines = ledger_path.read_text(encoding="utf-8").splitlines()
            self.assertEqual(len(raw_lines), 1)
            self.assertNotIn("\n", raw_lines[0])
            self.assertEqual(json.loads(raw_lines[0]), recorded_first)

            # Second append with optional repetition_note succeeds
            second = _sample_entry(
                "ep002-hormuz",
                released_at="2026-12-05",
                dominant_hex="#F4EAD5",
                accent_hex="#9E2A2B",
                palette_family="warm-parchment-crimson",
                visual_treatment="archival-halftone-print",
                hook_mechanic="counterfactual-stat",
                repetition_note="Part 2 of Maritime Chokepoints arc",
            )
            recorded_second = record_episode(ledger_path, second)
            self.assertEqual(recorded_second["repetition_note"], "Part 2 of Maritime Chokepoints arc")
            self.assertEqual(len(ledger_path.read_text(encoding="utf-8").splitlines()), 2)

            # Duplicate episode_id is rejected without mutating the ledger
            snapshot_before = ledger_path.read_text(encoding="utf-8")
            with self.assertRaises(ValueError) as ctx:
                record_episode(ledger_path, _sample_entry("ep001-malacca", released_at="2026-12-07"))
            self.assertIn("ep001-malacca", str(ctx.exception))
            self.assertEqual(ledger_path.read_text(encoding="utf-8"), snapshot_before)

            # Schema violations are rejected without mutating the ledger
            invalid_entries = [
                {k: v for k, v in _sample_entry("ep003-missing").items() if k != "structural_motif"},
                _sample_entry("ep004-extra", unexpected_key="nope"),
                _sample_entry("ep005-bad-hex", dominant_hex="1B2430"),
                _sample_entry("ep006-bad-date", released_at="2026-02-30"),
                _sample_entry("ep007-bad-date-fmt", released_at="12/07/2026"),
                _sample_entry("ep008-blank", palette_family="   "),
                _sample_entry("ep009-bad-note", repetition_note=123),
            ]
            for bad_entry in invalid_entries:
                with self.assertRaises(ValueError, msg=f"Expected ValueError for {bad_entry}"):
                    record_episode(ledger_path, bad_entry)
            self.assertEqual(ledger_path.read_text(encoding="utf-8"), snapshot_before)


class CheckVarietyPassThroughTests(unittest.TestCase):
    def test_unbranded_disabled_missing_empty_missing_signature_and_distinct_candidate_pass(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)

            # 1. Unbranded (studio-default) passes cleanly without any brands/ dir
            neutral = load_brand("studio-default", repo_root=root)
            bp_sig = _sample_blueprint("ep010", brand="studio-default", visual_signature=_sample_signature())
            res_neutral = check_variety(bp_sig, neutral, repo_root=root)
            self.assertEqual(res_neutral["status"], "PASS")
            self.assertEqual(res_neutral["advisories"], [])

            # 2. Brand with variety ledger disabled passes cleanly
            _write_synthetic_brand(root, "disabled_ch", variety={"ledger_enabled": False})
            disabled_brand = load_brand("disabled_ch", repo_root=root)
            res_disabled = check_variety(bp_sig, disabled_brand, repo_root=root)
            self.assertEqual(res_disabled["status"], "PASS")
            self.assertEqual(res_disabled["advisories"], [])

            # 3. Brand with enabled ledger but missing ledger file passes cleanly
            _write_synthetic_brand(root, "acme")
            acme = load_brand("acme", repo_root=root)
            res_missing = check_variety(bp_sig, acme, repo_root=root)
            self.assertEqual(res_missing["status"], "PASS")
            self.assertEqual(res_missing["advisories"], [])

            # 4. Brand with empty ledger file passes cleanly
            assert acme.variety.ledger_path is not None
            acme.variety.ledger_path.write_text("", encoding="utf-8")
            res_empty = check_variety(bp_sig, acme, repo_root=root)
            self.assertEqual(res_empty["status"], "PASS")
            self.assertEqual(res_empty["advisories"], [])

            # 5. Populated ledger + blueprint omitting visual_signature passes cleanly
            record_episode(acme.variety.ledger_path, _sample_entry("ep001-malacca"))
            bp_no_sig = _sample_blueprint("ep011", brand="acme", visual_signature=None)
            res_no_sig = check_variety(bp_no_sig, acme, repo_root=root)
            self.assertEqual(res_no_sig["status"], "PASS")
            self.assertEqual(res_no_sig["advisories"], [])

            # 6. Populated ledger + visually distinct candidate passes cleanly
            res_distinct = check_variety(
                _sample_blueprint("ep012-fresh", brand="acme", visual_signature=_sample_signature()),
                acme,
                repo_root=root,
            )
            self.assertEqual(res_distinct["status"], "PASS")
            self.assertEqual(res_distinct["advisories"], [])
            self.assertEqual(res_distinct["window_evaluated"], 1)


class VarietyTriggerTests(unittest.TestCase):
    def test_back_to_back_palette_echo_triggers_only_against_most_recent_episode(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(root, "acme")
            brand = load_brand("acme", repo_root=root)
            assert brand.variety.ledger_path is not None

            record_episode(brand.variety.ledger_path, _sample_entry("ep001-slate", dominant_hex="#1B2430"))

            # Near-identical dominant hex (#1F2937, Delta E_OK ~0.024 < 0.12), distinct facets/accent
            bp_echo = _sample_blueprint(
                "ep002-echo",
                brand="acme",
                visual_signature=_sample_signature(dominant_hex="#1F2937", palette_family="dark-slate-cobalt"),
            )
            report = check_variety(bp_echo, brand, repo_root=root)
            self.assertEqual(report["status"], "ADVISORY")
            codes = [a["code"] for a in report["advisories"]]
            self.assertEqual(codes, ["LEDGER_BACK_TO_BACK_PALETTE"])
            self.assertIn("ep001-slate", report["advisories"][0]["overlapping_episodes"])
            self.assertIn("ep001-slate", report["advisories"][0]["message"])

            # Once a warm-parchment episode is released in between, back-to-back palette no longer fires
            record_episode(
                brand.variety.ledger_path,
                _sample_entry(
                    "ep002-parchment",
                    released_at="2026-12-03",
                    dominant_hex="#F4EAD5",
                    accent_hex="#2A6F97",
                    palette_family="warm-parchment-cobalt",
                    visual_treatment="archival-halftone-print",
                    hook_mechanic="counterfactual-stat",
                    pacing_archetype="staccato-montage",
                    structural_motif="stacked-evidence-cards",
                ),
            )
            report_after = check_variety(bp_echo, brand, repo_root=root)
            self.assertEqual(report_after["status"], "PASS")
            self.assertEqual(report_after["advisories"], [])

    def test_back_to_back_treatment_and_hook_repeat_requires_both_matching_latest(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(root, "acme")
            brand = load_brand("acme", repo_root=root)
            assert brand.variety.ledger_path is not None

            record_episode(brand.variety.ledger_path, _sample_entry("ep001-malacca"))

            # Matching treatment + hook with distinct colors/pacing/motif -> Gower = 0.45 (< 0.70)
            bp_repeat = _sample_blueprint(
                "ep002-repeat",
                brand="acme",
                visual_signature=_sample_signature(
                    visual_treatment="3d-relief-bathymetry",
                    hook_mechanic="zoom-reveal",
                ),
            )
            report = check_variety(bp_repeat, brand, repo_root=root)
            self.assertEqual(report["status"], "ADVISORY")
            self.assertEqual([a["code"] for a in report["advisories"]], ["LEDGER_BACK_TO_BACK_TREATMENT_HOOK"])
            self.assertIn("ep001-malacca", report["advisories"][0]["overlapping_episodes"])
            self.assertIn("3d-relief-bathymetry", report["advisories"][0]["message"])
            self.assertIn("zoom-reveal", report["advisories"][0]["message"])

            # Matching only treatment (different hook) does NOT trigger back-to-back treatment+hook
            bp_partial = _sample_blueprint(
                "ep002-partial",
                brand="acme",
                visual_signature=_sample_signature(
                    visual_treatment="3d-relief-bathymetry",
                    hook_mechanic="kinetic-question",
                ),
            )
            report_partial = check_variety(bp_partial, brand, repo_root=root)
            self.assertEqual(report_partial["status"], "PASS")

    def test_high_recent_similarity_applies_exponential_recency_decay(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(root, "acme")
            brand = load_brand("acme", repo_root=root)
            assert brand.variety.ledger_path is not None

            # ep001-anchor will sit at rank 2 (decay 0.75^1 = 0.75) after ep002-contrast is added
            anchor = _sample_entry("ep001-anchor", released_at="2026-12-01")
            contrast_1 = _sample_entry(
                "ep002-contrast",
                released_at="2026-12-02",
                dominant_hex="#F4EAD5",
                accent_hex="#2A6F97",
                palette_family="warm-parchment-cobalt",
                visual_treatment="paper-cutout-diorama",
                hook_mechanic="split-before-after",
                pacing_archetype="slow-build-reveal",
                structural_motif="timeline-scrubber",
            )
            record_episode(brand.variety.ledger_path, anchor)
            record_episode(brand.variety.ledger_path, contrast_1)

            # Candidate identical to ep001-anchor: S = 1.0, weighted = 0.75 * 1.0 = 0.75 >= 0.70
            bp_twin = _sample_blueprint(
                "ep003-twin",
                brand="acme",
                visual_signature={
                    "dominant_hex": "#1B2430",
                    "accent_hex": "#E07A3F",
                    "palette_family": "midnight-slate-amber",
                    "visual_treatment": "3d-relief-bathymetry",
                    "hook_mechanic": "zoom-reveal",
                    "pacing_archetype": "brisk-explainer",
                    "structural_motif": "map-journey",
                },
            )
            report = check_variety(bp_twin, brand, repo_root=root)
            self.assertEqual(report["status"], "ADVISORY")
            self.assertEqual([a["code"] for a in report["advisories"]], ["LEDGER_HIGH_RECENT_SIMILARITY"])
            self.assertIn("ep001-anchor", report["advisories"][0]["overlapping_episodes"])
            self.assertIn("ep001-anchor", report["advisories"][0]["message"])

            # Pushing ep001-anchor to rank 3 reduces weight to 0.75^2 = 0.5625 (< 0.70) -> PASS
            contrast_2 = _sample_entry(
                "ep003-contrast-two",
                released_at="2026-12-03",
                dominant_hex="#134E4A",
                accent_hex="#FDE047",
                palette_family="deep-teal-citrine",
                visual_treatment="blueprint-linework",
                hook_mechanic="counterfactual-stat",
                pacing_archetype="staccato-montage",
                structural_motif="stacked-evidence-cards",
            )
            record_episode(brand.variety.ledger_path, contrast_2)
            report_decayed = check_variety(bp_twin, brand, repo_root=root)
            self.assertEqual(report_decayed["status"], "PASS")

    def test_facet_saturation_triggers_over_window_and_respects_fresh_choice_and_window_cutoff(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(root, "acme")
            brand = load_brand("acme", repo_root=root)
            assert brand.variety.ledger_path is not None

            # Two episodes within last 5 share structural_motif="map-journey" but distinct colors/hooks/treatments
            entries = [
                _sample_entry(
                    "ep001-journey-a",
                    released_at="2026-12-01",
                    dominant_hex="#1B2430",
                    accent_hex="#E07A3F",
                    visual_treatment="3d-relief-bathymetry",
                    hook_mechanic="zoom-reveal",
                    pacing_archetype="brisk-explainer",
                    structural_motif="map-journey",
                ),
                _sample_entry(
                    "ep002-cards",
                    released_at="2026-12-02",
                    dominant_hex="#F4EAD5",
                    accent_hex="#9E2A2B",
                    visual_treatment="archival-halftone-print",
                    hook_mechanic="counterfactual-stat",
                    pacing_archetype="slow-build-reveal",
                    structural_motif="stacked-evidence-cards",
                ),
                _sample_entry(
                    "ep003-journey-b",
                    released_at="2026-12-03",
                    dominant_hex="#134E4A",
                    accent_hex="#FDE047",
                    visual_treatment="blueprint-linework",
                    hook_mechanic="kinetic-question",
                    pacing_archetype="staccato-montage",
                    structural_motif="map-journey",
                ),
                _sample_entry(
                    "ep004-timeline",
                    released_at="2026-12-04",
                    dominant_hex="#3B1D5A",
                    accent_hex="#38BDF8",
                    visual_treatment="flat-editorial-collage",
                    hook_mechanic="split-before-after",
                    pacing_archetype="measured-essay",
                    structural_motif="timeline-scrubber",
                ),
            ]
            for entry in entries:
                record_episode(brand.variety.ledger_path, entry)

            # Candidate choosing structural_motif="map-journey" becomes 3rd occurrence (> max_facet_repeats=2)
            bp_saturated = _sample_blueprint(
                "ep005-journey-c",
                brand="acme",
                visual_signature=_sample_signature(
                    dominant_hex="#F8FAFC",
                    accent_hex="#DC2626",
                    visual_treatment="isometric-cutaway",
                    hook_mechanic="cold-open-artifact",
                    pacing_archetype="escalating-reveal",
                    structural_motif="map-journey",
                ),
            )
            report = check_variety(bp_saturated, brand, repo_root=root)
            self.assertEqual(report["status"], "ADVISORY")
            self.assertEqual([a["code"] for a in report["advisories"]], ["LEDGER_FACET_SATURATION"])
            advisory = report["advisories"][0]
            self.assertEqual(advisory["facet"], "structural_motif")
            self.assertEqual(set(advisory["overlapping_episodes"]), {"ep001-journey-a", "ep003-journey-b"})
            self.assertIn("map-journey", advisory["message"])
            self.assertIn("ep001-journey-a", advisory["message"])
            self.assertIn("ep003-journey-b", advisory["message"])

            # Fresh motif passes even when prior episodes used map-journey repeatedly
            bp_fresh = _sample_blueprint(
                "ep005-fresh-motif",
                brand="acme",
                visual_signature=_sample_signature(
                    dominant_hex="#F8FAFC",
                    accent_hex="#DC2626",
                    visual_treatment="isometric-cutaway",
                    hook_mechanic="cold-open-artifact",
                    pacing_archetype="escalating-reveal",
                    structural_motif="annotated-diagram",
                ),
            )
            self.assertEqual(check_variety(bp_fresh, brand, repo_root=root)["status"], "PASS")

            # Add 2 more non-map-journey episodes so ep001-journey-a falls outside the 5-episode window
            for idx, (dom, acc) in enumerate([("#4C1D95", "#F59E0B"), ("#0B3B2E", "#FB7185")], start=5):
                record_episode(
                    brand.variety.ledger_path,
                    _sample_entry(
                        f"ep00{idx}-other",
                        released_at=f"2026-12-0{idx}",
                        dominant_hex=dom,
                        accent_hex=acc,
                        visual_treatment=f"treatment-{idx}",
                        hook_mechanic=f"hook-{idx}",
                        pacing_archetype=f"pacing-{idx}",
                        structural_motif=f"motif-{idx}",
                    ),
                )
            # Now last 5 are ep002..ep006 -> only ep003-journey-b has map-journey (1 < 2) -> PASS
            self.assertEqual(check_variety(bp_saturated, brand, repo_root=root)["status"], "PASS")

    def test_tracked_facets_allows_show_package_dna_while_rotating_episode_facets(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(
                root,
                "showpkg",
                variety={
                    "ledger_enabled": True,
                    "ledger_file": "visual_ledger.jsonl",
                    "window_episodes": 5,
                    "recency_decay": 0.75,
                    "min_oklab_delta_e": 0.14,
                    "max_window_similarity": 0.70,
                    "max_facet_repeats": 2,
                    "tracked_facets": [
                        "accent_hex",
                        "hook_mechanic",
                        "pacing_archetype",
                        "structural_motif",
                    ],
                },
            )
            brand = load_brand("showpkg", repo_root=root)
            assert brand.variety.ledger_path is not None

            record_episode(brand.variety.ledger_path, _sample_entry("ep001-strait"))

            # Reuses dominant_hex + visual_treatment (Brand Show Package DNA), rotates all tracked Episode facets -> PASS
            bp_rotated = _sample_blueprint(
                "ep002-canal",
                brand="showpkg",
                visual_signature={
                    "dominant_hex": "#1B2430",
                    "accent_hex": "#22D3EE",
                    "palette_family": "midnight-slate-cyan",
                    "visual_treatment": "3d-relief-bathymetry",
                    "hook_mechanic": "deadpan-gag-flip",
                    "pacing_archetype": "mystery-cause-effect",
                    "structural_motif": "split-benchmark",
                },
            )
            rep_pass = check_variety(bp_rotated, brand, repo_root=root)
            self.assertEqual(rep_pass["status"], "PASS", rep_pass)
            self.assertEqual(
                rep_pass["tracked_facets"],
                ["accent_hex", "hook_mechanic", "pacing_archetype", "structural_motif"],
            )

            # Repeats tracked accent_hex + hook_mechanic + pacing_archetype + structural_motif -> ADVISORY
            bp_repeat = _sample_blueprint(
                "ep002-repeat",
                brand="showpkg",
                visual_signature={
                    "dominant_hex": "#1B2430",
                    "accent_hex": "#E07A3F",
                    "palette_family": "midnight-slate-amber",
                    "visual_treatment": "3d-relief-bathymetry",
                    "hook_mechanic": "zoom-reveal",
                    "pacing_archetype": "brisk-explainer",
                    "structural_motif": "map-journey",
                },
            )
            rep_adv = check_variety(bp_repeat, brand, repo_root=root)
            self.assertEqual(rep_adv["status"], "ADVISORY", rep_adv)
            codes = {a["code"] for a in rep_adv["advisories"]}
            self.assertIn("LEDGER_BACK_TO_BACK_PALETTE", codes)
            self.assertIn("LEDGER_HIGH_RECENT_SIMILARITY", codes)
            self.assertNotIn("LEDGER_BACK_TO_BACK_TREATMENT_HOOK", codes)


class RationaleAcknowledgementTests(unittest.TestCase):
    def test_non_empty_rationale_downgrades_triggered_advisories_to_acknowledged_preserving_advisories(self) -> None:
        from studio.pipeline.brand import load_brand
        from studio.pipeline.visual_ledger import check_variety, record_episode

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(root, "acme")
            brand = load_brand("acme", repo_root=root)
            assert brand.variety.ledger_path is not None

            record_episode(brand.variety.ledger_path, _sample_entry("ep001-part1"))

            identical_sig = {
                "dominant_hex": "#1B2430",
                "accent_hex": "#E07A3F",
                "palette_family": "midnight-slate-amber",
                "visual_treatment": "3d-relief-bathymetry",
                "hook_mechanic": "zoom-reveal",
                "pacing_archetype": "brisk-explainer",
                "structural_motif": "map-journey",
            }

            # Non-empty rationale downgrades ADVISORY -> ACKNOWLEDGED while keeping advisories visible
            bp_ack = _sample_blueprint(
                "ep002-part2",
                brand="acme",
                visual_signature=identical_sig,
                visual_variety_rationale="Part 2 of Maritime Chokepoints two-part arc.",
            )
            ack_report = check_variety(bp_ack, brand, repo_root=root)
            self.assertEqual(ack_report["status"], "ACKNOWLEDGED")
            self.assertEqual(ack_report["rationale"], "Part 2 of Maritime Chokepoints two-part arc.")
            codes = {a["code"] for a in ack_report["advisories"]}
            self.assertEqual(
                codes,
                {
                    "LEDGER_BACK_TO_BACK_PALETTE",
                    "LEDGER_BACK_TO_BACK_TREATMENT_HOOK",
                    "LEDGER_HIGH_RECENT_SIMILARITY",
                },
            )

            # Whitespace-only rationale does NOT downgrade ADVISORY
            bp_blank_rat = _sample_blueprint(
                "ep002-blank",
                brand="acme",
                visual_signature=identical_sig,
                visual_variety_rationale="   \t  ",
            )
            blank_report = check_variety(bp_blank_rat, brand, repo_root=root)
            self.assertEqual(blank_report["status"], "ADVISORY")
            self.assertIsNone(blank_report["rationale"])

            # Non-string rationale raises ValueError
            bp_bad_rat = _sample_blueprint(
                "ep002-bad-rat",
                brand="acme",
                visual_signature=identical_sig,
                visual_variety_rationale=42,  # type: ignore[arg-type]
            )
            with self.assertRaises(ValueError):
                check_variety(bp_bad_rat, brand, repo_root=root)


class VisualLedgerCliTests(unittest.TestCase):
    def test_cli_check_exits_zero_for_pass_advisory_acknowledged_and_nonzero_for_malformed_input(self) -> None:
        cli_path = REPO_ROOT / "studio" / "pipeline" / "visual_ledger.py"

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_synthetic_brand(root, "acme")

            # Record an episode via CLI (--brand + --entry-json + --repo-root)
            entry_file = root / "ep001_entry.json"
            entry_file.write_text(json.dumps(_sample_entry("ep001-malacca")), encoding="utf-8")
            rec_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "record",
                    "--brand",
                    "acme",
                    "--entry-json",
                    str(entry_file),
                    "--repo-root",
                    str(root),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(rec_proc.returncode, 0, msg=rec_proc.stderr)
            self.assertEqual(json.loads(rec_proc.stdout)["episode_id"], "ep001-malacca")

            # Duplicate record via CLI exits non-zero
            dup_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "record",
                    "--brand",
                    "acme",
                    "--entry-json",
                    str(entry_file),
                    "--repo-root",
                    str(root),
                ],
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(dup_proc.returncode, 0)

            # Record via --ledger directly works too
            direct_ledger = root / "custom_ledger.jsonl"
            direct_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "record",
                    "--ledger",
                    str(direct_ledger),
                    "--entry-json",
                    str(entry_file),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(direct_proc.returncode, 0, msg=direct_proc.stderr)
            self.assertEqual(len(direct_ledger.read_text(encoding="utf-8").splitlines()), 1)

            # CLI check -> PASS (exit 0) and writes --out JSON
            bp_pass = root / "bp_pass.json"
            bp_pass.write_text(
                json.dumps(_sample_blueprint("ep002-fresh", brand="acme", visual_signature=_sample_signature())),
                encoding="utf-8",
            )
            out_pass = root / "reports" / "pass_report.json"
            pass_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "check",
                    "--blueprint",
                    str(bp_pass),
                    "--brand",
                    "acme",
                    "--repo-root",
                    str(root),
                    "--out",
                    str(out_pass),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(pass_proc.returncode, 0, msg=pass_proc.stderr)
            self.assertEqual(json.loads(pass_proc.stdout)["status"], "PASS")
            self.assertEqual(json.loads(out_pass.read_text(encoding="utf-8"))["status"], "PASS")

            # CLI check -> ADVISORY (still exit 0!)
            bp_adv = root / "bp_adv.json"
            bp_adv.write_text(
                json.dumps(
                    _sample_blueprint(
                        "ep002-echo",
                        brand="acme",
                        visual_signature=_sample_signature(dominant_hex="#1F2937"),
                    )
                ),
                encoding="utf-8",
            )
            adv_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "check",
                    "--blueprint",
                    str(bp_adv),
                    "--brand",
                    "acme",
                    "--repo-root",
                    str(root),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(adv_proc.returncode, 0, msg=adv_proc.stderr)
            adv_payload = json.loads(adv_proc.stdout)
            self.assertEqual(adv_payload["status"], "ADVISORY")
            self.assertEqual([a["code"] for a in adv_payload["advisories"]], ["LEDGER_BACK_TO_BACK_PALETTE"])

            # CLI check -> ACKNOWLEDGED (still exit 0!)
            bp_ack = root / "bp_ack.json"
            bp_ack.write_text(
                json.dumps(
                    _sample_blueprint(
                        "ep002-ack",
                        brand="acme",
                        visual_signature=_sample_signature(dominant_hex="#1F2937"),
                        visual_variety_rationale="Intentional visual callback to ep001.",
                    )
                ),
                encoding="utf-8",
            )
            ack_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "check",
                    "--blueprint",
                    str(bp_ack),
                    "--brand",
                    "acme",
                    "--repo-root",
                    str(root),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(ack_proc.returncode, 0, msg=ack_proc.stderr)
            ack_payload = json.loads(ack_proc.stdout)
            self.assertEqual(ack_payload["status"], "ACKNOWLEDGED")
            self.assertEqual(ack_payload["rationale"], "Intentional visual callback to ep001.")

            # CLI check -> unbranded studio-default exits 0 with PASS
            neutral_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "check",
                    "--blueprint",
                    str(bp_adv),
                    "--brand",
                    "studio-default",
                    "--repo-root",
                    str(root),
                ],
                capture_output=True,
                text=True,
            )
            self.assertEqual(neutral_proc.returncode, 0, msg=neutral_proc.stderr)
            self.assertEqual(json.loads(neutral_proc.stdout)["status"], "PASS")

            # CLI check -> malformed JSON exits non-zero
            bp_malformed = root / "bp_broken.json"
            bp_malformed.write_text("{broken json", encoding="utf-8")
            bad_proc = subprocess.run(
                [
                    sys.executable,
                    str(cli_path),
                    "check",
                    "--blueprint",
                    str(bp_malformed),
                    "--brand",
                    "acme",
                    "--repo-root",
                    str(root),
                ],
                capture_output=True,
                text=True,
            )
            self.assertNotEqual(bad_proc.returncode, 0)


if __name__ == "__main__":
    unittest.main()
