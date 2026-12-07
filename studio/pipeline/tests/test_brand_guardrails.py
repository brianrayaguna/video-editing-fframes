#!/usr/bin/env python3
"""External-behavior tests for the governed declarative Brand contract and guardrails loader."""

from __future__ import annotations

import json
import sys
import tempfile
import unittest
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[3]
if str(REPO_ROOT) not in sys.path:
    sys.path.insert(0, str(REPO_ROOT))


def _valid_manifest(brand_id: str = "acme", **overrides: object) -> dict:
    manifest: dict = {
        "$schema": "../../studio/schemas/brand.schema.json",
        "schema_version": 1,
        "brand_id": brand_id,
        "display_name": "Acme Documentary",
        "status": "active",
        "tagline": "Concise documentary essays.",
        "format": {
            "aspect_ratio": "16:9",
            "width": 1920,
            "height": 1080,
            "fps": 30,
        },
        "audio": {
            "loudness_profile": "ebu_r128",
            "custom_loudness": None,
            "visual_lead_f": -2,
            "audio_prelap_f": -4.0,
        },
        "pacing": {
            "wpm_range": [145.0, 190.0],
            "subtitle_mode": "broadcast_standard",
        },
        "editorial": {
            "audience": "Documentary viewers",
            "voice": "Measured, primary-source analytical tone.",
            "anti_slop_rules": [
                "No filler transition swooshes.",
                "Every factual claim cites its source.",
            ],
        },
        "show_package": {
            "kit_crate": "acme-kit",
            "watermark_hint": "Subtle bottom-right mark on closing card.",
            "bumper_hint": "0.5s tail sting only.",
            "default_typography_hint": "Inter + Newsreader",
        },
        "variety": {
            "ledger_enabled": True,
            "ledger_file": "visual_ledger.jsonl",
            "window_episodes": 6,
            "recency_decay": 0.8,
            "min_oklab_delta_e": 0.14,
            "max_window_similarity": 0.68,
            "max_facet_repeats": 3,
        },
    }
    manifest.update(overrides)
    return manifest


def _write_brand_manifest(
    repo_root: Path,
    brand_id: str,
    payload: dict,
    *,
    create_kit: bool = True,
) -> Path:
    brand_dir = repo_root / "brands" / brand_id
    brand_dir.mkdir(parents=True, exist_ok=True)
    path = brand_dir / "brand.json"
    path.write_text(json.dumps(payload, indent=2), encoding="utf-8")
    pkg = payload.get("show_package")
    if create_kit and isinstance(pkg, dict):
        kit_crate = pkg.get("kit_crate")
        if isinstance(kit_crate, str) and kit_crate.strip():
            kit_dir = brand_dir / "kit"
            kit_dir.mkdir(parents=True, exist_ok=True)
            (kit_dir / "Cargo.toml").write_text(
                f'[package]\nname = "{kit_crate}"\nversion = "0.1.0"\nedition = "2024"\n',
                encoding="utf-8",
            )
    return path


class BrandGuardrailsTests(unittest.TestCase):
    def test_studio_default_fallback_requires_no_brands_directory_and_hides_fs_paths(self) -> None:
        from studio.pipeline.brand import (
            STUDIO_BASE_RULE_TO_FAULT,
            BrandGuardrails,
            load_brand,
        )

        with tempfile.TemporaryDirectory() as td:
            empty_root = Path(td)
            self.assertFalse((empty_root / "brands").exists())

            for alias in (None, "", "studio-default", "studio", "neutral", "none", "  STUDIO-DEFAULT  "):
                guardrails = load_brand(alias, repo_root=empty_root)
                self.assertIsInstance(guardrails, BrandGuardrails)
                self.assertEqual(guardrails.brand_id, "studio-default")
                self.assertTrue(guardrails.is_neutral_default)
                self.assertIsNone(guardrails.format)
                self.assertEqual(guardrails.loudness_profile, "social_youtube")
                self.assertIsNone(guardrails.custom_loudness)
                self.assertEqual(guardrails.wpm_range, (130.0, 215.0))
                self.assertEqual(guardrails.visual_lead_f, -3)
                self.assertEqual(guardrails.audio_prelap_f, -3.5)
                self.assertFalse(guardrails.variety.ledger_enabled)
                self.assertIsNone(guardrails.variety.ledger_path)
                self.assertEqual(guardrails.rule_to_fault, STUDIO_BASE_RULE_TO_FAULT)
                self.assertFalse(hasattr(guardrails, "tokens_dir"))
                self.assertFalse(hasattr(guardrails, "analysis_dir"))

            # Default brand_id argument also resolves studio-default
            omitted = load_brand(repo_root=empty_root)
            self.assertEqual(omitted.brand_id, "studio-default")
            self.assertTrue(omitted.is_neutral_default)

    def test_load_valid_custom_brand_manifest_and_schema_contract(self) -> None:
        from studio.pipeline.brand import (
            BrandFormat,
            EditorialGuardrails,
            ShowPackageConfig,
            VarietyConfig,
            load_brand,
        )

        schema_path = REPO_ROOT / "studio" / "schemas" / "brand.schema.json"
        self.assertTrue(schema_path.is_file(), f"Missing {schema_path}")
        schema = json.loads(schema_path.read_text(encoding="utf-8"))
        self.assertEqual(schema.get("$schema"), "https://json-schema.org/draft/2020-12/schema")
        self.assertIs(schema.get("additionalProperties"), False)
        for forbidden in ("tokens", "playbooks", "exemplars", "schemas", "analysis", "tools"):
            self.assertNotIn(forbidden, schema.get("properties", {}))

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_brand_manifest(root, "acme", _valid_manifest("acme"))

            guardrails = load_brand("acme", repo_root=root)
            self.assertEqual(guardrails.brand_id, "acme")
            self.assertEqual(guardrails.display_name, "Acme Documentary")
            self.assertEqual(guardrails.status, "active")
            self.assertEqual(guardrails.tagline, "Concise documentary essays.")
            self.assertFalse(guardrails.is_neutral_default)
            self.assertEqual(guardrails.format, BrandFormat("16:9", 1920, 1080, 30))
            self.assertEqual(guardrails.loudness_profile, "ebu_r128")
            self.assertIsNone(guardrails.custom_loudness)
            self.assertEqual(guardrails.wpm_range, (145.0, 190.0))
            self.assertEqual(guardrails.subtitle_mode, "broadcast_standard")
            self.assertEqual(guardrails.visual_lead_f, -2)
            self.assertEqual(guardrails.audio_prelap_f, -4.0)
            self.assertEqual(
                guardrails.editorial,
                EditorialGuardrails(
                    audience="Documentary viewers",
                    voice="Measured, primary-source analytical tone.",
                    anti_slop_rules=(
                        "No filler transition swooshes.",
                        "Every factual claim cites its source.",
                    ),
                ),
            )
            self.assertEqual(
                guardrails.show_package,
                ShowPackageConfig(
                    kit_crate="acme-kit",
                    watermark_hint="Subtle bottom-right mark on closing card.",
                    bumper_hint="0.5s tail sting only.",
                    default_typography_hint="Inter + Newsreader",
                ),
            )
            self.assertEqual(
                guardrails.variety,
                VarietyConfig(
                    ledger_enabled=True,
                    ledger_file="visual_ledger.jsonl",
                    ledger_path=root / "brands" / "acme" / "visual_ledger.jsonl",
                    window_episodes=6,
                    recency_decay=0.8,
                    min_oklab_delta_e=0.14,
                    max_window_similarity=0.68,
                    max_facet_repeats=3,
                ),
            )
            self.assertEqual(guardrails.rule_to_fault["missing_asset"], "F_retrieval")
            self.assertFalse(hasattr(guardrails, "tokens_dir"))
            self.assertFalse(hasattr(guardrails, "analysis_dir"))

    def test_resolve_loudness_spec_named_presets_custom_corridor_and_overrides(self) -> None:
        from studio.pipeline.brand import (
            BrandValidationError,
            LoudnessSpec,
            load_brand,
            resolve_loudness_spec,
        )

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            default_brand = load_brand("studio-default", repo_root=root)

            # Studio default resolves to social_youtube (-14 LUFS)
            default_spec = resolve_loudness_spec(default_brand)
            self.assertEqual(default_spec, LoudnessSpec("social_youtube", -14.0, -16.0, -12.0, -1.0))

            # Explicit override_profile selects broadcast/social presets
            ebu = resolve_loudness_spec(default_brand, override_profile="broadcast_ebu_r128")
            self.assertEqual(ebu.target_lufs, -23.0)
            self.assertEqual(ebu.min_lufs, -23.5)
            self.assertEqual(ebu.max_lufs, -22.5)
            self.assertEqual(ebu.max_true_peak_db, -1.0)

            atsc = resolve_loudness_spec(default_brand, override_profile="broadcast_atsc_a85")
            self.assertEqual(atsc.target_lufs, -24.0)
            self.assertEqual(atsc.max_true_peak_db, -2.0)

            tiktok = resolve_loudness_spec(default_brand, override_profile="social_tiktok_reels")
            self.assertEqual(tiktok.target_lufs, -14.0)

            netflix = resolve_loudness_spec(default_brand, override_profile="netflix")
            self.assertEqual(netflix.target_lufs, -27.0)

            # Custom declarative loudness corridor in brand.json
            custom_manifest = _valid_manifest(
                "cinecast",
                audio={
                    "loudness_profile": "custom",
                    "custom_loudness": {
                        "name": "cinecast_pod",
                        "target_lufs": -18.6,
                        "min_lufs": -20.0,
                        "max_lufs": -17.0,
                        "max_true_peak_db": -1.5,
                    },
                    "visual_lead_f": -3,
                    "audio_prelap_f": -3.5,
                },
            )
            _write_brand_manifest(root, "cinecast", custom_manifest)
            cinecast = load_brand("cinecast", repo_root=root)

            resolved = resolve_loudness_spec(cinecast)
            self.assertEqual(
                resolved,
                LoudnessSpec("cinecast_pod", -18.6, -20.0, -17.0, -1.5),
            )

            # Explicit CLI override takes precedence over custom corridor
            overridden = resolve_loudness_spec(cinecast, override_profile="atsc_a85")
            self.assertEqual(overridden, LoudnessSpec("atsc_a85", -24.0, -26.0, -22.0, -2.0))

            # Unknown override raises BrandValidationError (ValueError subclass)
            with self.assertRaises(BrandValidationError):
                resolve_loudness_spec(cinecast, override_profile="nonexistent_loudness_preset")

    def test_rejects_forbidden_legacy_template_keys_and_schema_violations(self) -> None:
        from studio.pipeline.brand import BrandValidationError, load_brand

        self.assertTrue(issubclass(BrandValidationError, ValueError))

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)

            # Every legacy visual-template key must fail fast with a clear message
            forbidden_payloads = {
                "tokens": {"colors": {"bg": "#000000"}},
                "playbooks": ["editorial_v1"],
                "exemplars": ["strip_01.png"],
                "schemas": {"spec": "v1"},
                "analysis": {"analyzer_script": "analysis/analyze_samples.py"},
                "tools": {"hd_map_fetcher": "tools/fetch_hd_map.py"},
            }
            for key, value in forbidden_payloads.items():
                brand_id = f"bad_{key}"
                manifest = _valid_manifest(brand_id)
                manifest[key] = value
                _write_brand_manifest(root, brand_id, manifest)
                with self.assertRaises(BrandValidationError) as ctx:
                    load_brand(brand_id, repo_root=root)
                self.assertIn(key, str(ctx.exception))

            # Unknown extra top-level and nested properties rejected (additionalProperties: false)
            extra_top = _valid_manifest("extra_top")
            extra_top["color_palette"] = ["#112233"]
            _write_brand_manifest(root, "extra_top", extra_top)
            with self.assertRaises(BrandValidationError):
                load_brand("extra_top", repo_root=root)

            extra_nested = _valid_manifest("extra_nested")
            extra_nested["format"]["codec"] = "h264"
            _write_brand_manifest(root, "extra_nested", extra_nested)
            with self.assertRaises(BrandValidationError):
                load_brand("extra_nested", repo_root=root)

            # Wrong schema_version (unsupported integer, bool, or string)
            for bad_ver in (2, True, "1"):
                bad_v = _valid_manifest("bad_ver", schema_version=bad_ver)
                _write_brand_manifest(root, "bad_ver", bad_v)
                with self.assertRaises(BrandValidationError):
                    load_brand("bad_ver", repo_root=root)

            # Missing required section
            missing_editorial = _valid_manifest("missing_ed")
            del missing_editorial["editorial"]
            _write_brand_manifest(root, "missing_ed", missing_editorial)
            with self.assertRaises(BrandValidationError):
                load_brand("missing_ed", repo_root=root)

            # Inverted wpm_range
            bad_wpm = _valid_manifest("bad_wpm", pacing={"wpm_range": [210.0, 140.0]})
            _write_brand_manifest(root, "bad_wpm", bad_wpm)
            with self.assertRaises(BrandValidationError):
                load_brand("bad_wpm", repo_root=root)

            # Custom loudness profile without custom_loudness object
            missing_custom = _valid_manifest(
                "missing_custom",
                audio={"loudness_profile": "custom", "custom_loudness": None},
            )
            _write_brand_manifest(root, "missing_custom", missing_custom)
            with self.assertRaises(BrandValidationError):
                load_brand("missing_custom", repo_root=root)

            # Custom loudness with inverted bounds (min_lufs > target_lufs)
            bad_loudness = _valid_manifest(
                "bad_loudness",
                audio={
                    "loudness_profile": "custom",
                    "custom_loudness": {
                        "target_lufs": -22.0,
                        "min_lufs": -18.0,
                        "max_lufs": -16.0,
                        "max_true_peak_db": -1.0,
                    },
                },
            )
            _write_brand_manifest(root, "bad_loudness", bad_loudness)
            with self.assertRaises(BrandValidationError):
                load_brand("bad_loudness", repo_root=root)

            # Path traversal in brand_id or ledger_file rejected
            with self.assertRaises(BrandValidationError):
                load_brand("../escape", repo_root=root)

            bad_ledger = _valid_manifest("bad_ledger", variety={"ledger_file": "../escape.jsonl"})
            _write_brand_manifest(root, "bad_ledger", bad_ledger)
            with self.assertRaises(BrandValidationError):
                load_brand("bad_ledger", repo_root=root)

            # Simultaneous named loudness_profile and non-null custom_loudness rejected (oneOf mutual exclusion)
            shadow_loudness = _valid_manifest(
                "shadow_loudness",
                audio={
                    "loudness_profile": "social_youtube",
                    "custom_loudness": {
                        "target_lufs": -18.0,
                        "min_lufs": -20.0,
                        "max_lufs": -16.0,
                        "max_true_peak_db": -1.0,
                    },
                },
            )
            _write_brand_manifest(root, "shadow_loudness", shadow_loudness)
            with self.assertRaises(BrandValidationError):
                load_brand("shadow_loudness", repo_root=root)

            # Unsupported free-text subtitle_mode rejected
            bad_sub = _valid_manifest(
                "bad_sub",
                pacing={"wpm_range": [140.0, 195.0], "subtitle_mode": "editorial_clean"},
            )
            _write_brand_manifest(root, "bad_sub", bad_sub)
            with self.assertRaises(BrandValidationError):
                load_brand("bad_sub", repo_root=root)

            # Pruned extra_rule_to_fault key rejected
            bad_extra = _valid_manifest("bad_extra")
            bad_extra["extra_rule_to_fault"] = {"RULE_X": "F_retrieval"}
            _write_brand_manifest(root, "bad_extra", bad_extra)
            with self.assertRaises(BrandValidationError):
                load_brand("bad_extra", repo_root=root)

            # Missing or mismatched kit/Cargo.toml rejected when show_package.kit_crate is declared
            missing_kit = _valid_manifest("missing_kit")
            _write_brand_manifest(root, "missing_kit", missing_kit, create_kit=False)
            with self.assertRaises(BrandValidationError):
                load_brand("missing_kit", repo_root=root)

            wrong_kit = _valid_manifest("wrong_kit")
            _write_brand_manifest(root, "wrong_kit", wrong_kit, create_kit=False)
            wrong_kit_dir = root / "brands" / "wrong_kit" / "kit"
            wrong_kit_dir.mkdir(parents=True)
            (wrong_kit_dir / "Cargo.toml").write_text(
                '[package]\nname = "different-crate"\nversion = "0.1.0"\n',
                encoding="utf-8",
            )
            with self.assertRaises(BrandValidationError):
                load_brand("wrong_kit", repo_root=root)

            # Directory slug vs brand_id mismatch
            mismatch = _valid_manifest("other_slug")
            _write_brand_manifest(root, "folder_slug", mismatch)
            with self.assertRaises(BrandValidationError):
                load_brand("folder_slug", repo_root=root)

            # Unregistered non-neutral brand fails fast
            with self.assertRaises(BrandValidationError):
                load_brand("unregistered_channel", repo_root=root)

            # Malformed JSON fails fast
            broken_dir = root / "brands" / "broken_json"
            broken_dir.mkdir(parents=True)
            (broken_dir / "brand.json").write_text("{not valid json", encoding="utf-8")
            with self.assertRaises(BrandValidationError):
                load_brand("broken_json", repo_root=root)

    def test_minimal_brand_without_optional_sections_uses_clean_defaults(self) -> None:
        from studio.pipeline.brand import ShowPackageConfig, load_brand

        minimal = {
            "schema_version": 1,
            "brand_id": "minimal",
            "display_name": "Minimal Channel",
            "format": {"aspect_ratio": "9:16", "width": 1080, "height": 1920, "fps": 30},
            "audio": {"loudness_profile": "social_youtube"},
            "pacing": {"wpm_range": [140, 195]},
            "editorial": {"voice": "Direct and concise.", "anti_slop_rules": []},
        }
        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_brand_manifest(root, "minimal", minimal)
            guardrails = load_brand("minimal", repo_root=root)
            self.assertEqual(guardrails.status, "active")
            self.assertEqual(guardrails.visual_lead_f, -3)
            self.assertEqual(guardrails.audio_prelap_f, -3.5)
            self.assertEqual(guardrails.show_package, ShowPackageConfig())
            self.assertFalse(guardrails.variety.ledger_enabled)
            self.assertIsNone(guardrails.variety.ledger_path)

    def test_geoverum_manifest_conforms_to_governed_show_package_contract(self) -> None:
        from studio.pipeline.brand import BrandFormat, load_brand, resolve_loudness_spec

        geoverum = load_brand("geoverum", repo_root=REPO_ROOT)
        self.assertEqual(geoverum.brand_id, "geoverum")
        self.assertEqual(geoverum.display_name, "Geoverum")
        self.assertFalse(geoverum.is_neutral_default)
        self.assertEqual(geoverum.format, BrandFormat("9:16", 1080, 1920, 30))
        self.assertEqual(geoverum.loudness_profile, "social_youtube")
        self.assertEqual(resolve_loudness_spec(geoverum).target_lufs, -14.0)
        self.assertTrue(geoverum.variety.ledger_enabled)
        self.assertEqual(
            geoverum.variety.tracked_facets,
            ("accent_hex", "hook_mechanic", "pacing_archetype", "structural_motif"),
        )
        self.assertEqual(
            geoverum.variety.ledger_path,
            REPO_ROOT / "brands" / "geoverum" / "visual_ledger.jsonl",
        )
        self.assertTrue((REPO_ROOT / "brands" / "geoverum" / "DIRECTING.md").is_file())
        self.assertTrue(geoverum.directing.require_beatboard_fields)
        self.assertEqual(geoverum.directing.max_stroke_px, 2.5)
        self.assertEqual(geoverum.directing.subtitle_words_range, (1, 4))
        self.assertEqual(geoverum.telemetry.min_motion_mad_mean, 7.0)
        self.assertFalse(hasattr(geoverum, "tokens_dir"))
        self.assertFalse(hasattr(geoverum, "analysis_dir"))

    def test_rejects_unwired_directing_block_and_validates_tracked_facets(self) -> None:
        from studio.pipeline.brand import BrandValidationError, load_brand

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)

            # Directing prose belongs in DIRECTING.md, never inside brand.json
            with_directing = _valid_manifest("prose_in_json")
            with_directing["directing"] = {"narrative_blueprint": "Should live in DIRECTING.md"}
            _write_brand_manifest(root, "prose_in_json", with_directing)
            with self.assertRaises(BrandValidationError):
                load_brand("prose_in_json", repo_root=root)

            # Valid tracked_facets subset loads cleanly
            valid_facets = _valid_manifest(
                "show_pkg",
                variety={
                    "ledger_enabled": True,
                    "tracked_facets": ["accent_hex", "hook_mechanic", "structural_motif"],
                },
            )
            _write_brand_manifest(root, "show_pkg", valid_facets)
            loaded = load_brand("show_pkg", repo_root=root)
            self.assertEqual(
                loaded.variety.tracked_facets,
                ("accent_hex", "hook_mechanic", "structural_motif"),
            )

            # Invalid, empty, unwired (palette_family), or duplicate tracked_facets fail fast
            for slug, bad_facets in (
                ("empty_facets", []),
                ("unknown_facet", ["accent_hex", "camera_rig"]),
                ("unscored_palette_family", ["palette_family"]),
                ("dup_facet", ["accent_hex", "accent_hex"]),
            ):
                manifest = _valid_manifest(slug, variety={"ledger_enabled": True, "tracked_facets": bad_facets})
                _write_brand_manifest(root, slug, manifest)
                with self.assertRaises(BrandValidationError):
                    load_brand(slug, repo_root=root)

    def test_scaffold_and_list_brands_roundtrip_and_reject_duplicates(self) -> None:
        from studio.pipeline.brand import BrandValidationError, list_brands, load_brand, main, scaffold_brand

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            self.assertEqual(list_brands(repo_root=root), [])

            created = scaffold_brand(
                "history-brief",
                display_name="History Brief",
                aspect_ratio="16:9",
                width=1920,
                height=1080,
                fps=60,
                repo_root=root,
            )
            self.assertTrue((created / "brand.json").is_file())
            self.assertTrue((created / "DIRECTING.md").is_file())
            self.assertTrue((created / "visual_ledger.jsonl").is_file())
            self.assertTrue((created / "README.md").is_file())

            loaded = load_brand("history-brief", repo_root=root)
            self.assertEqual(loaded.brand_id, "history-brief")
            self.assertEqual(loaded.display_name, "History Brief")
            self.assertEqual(loaded.status, "uncalibrated")
            self.assertEqual(loaded.format.width, 1920)
            self.assertEqual(loaded.format.fps, 60)

            with self.assertRaises(BrandValidationError):
                scaffold_brand("history-brief", repo_root=root)
            with self.assertRaises(BrandValidationError):
                scaffold_brand("studio-default", repo_root=root)

            # Second brand via CLI init + CLI list --json
            rc_init = main(["init", "science-atlas", "--repo-root", str(root)])
            self.assertEqual(rc_init, 0)

            rows = list_brands(repo_root=root)
            self.assertEqual([r["brand_id"] for r in rows], ["history-brief", "science-atlas"])
            self.assertEqual(rows[0]["ledger_episodes"], 0)
            self.assertIn("1920x1080", rows[0]["format"])

    def test_resolve_brand_precedence_and_validate_blueprint_format(self) -> None:
        from studio.pipeline.brand import (
            resolve_brand,
            resolve_loudness_spec,
            validate_blueprint_format,
        )

        with tempfile.TemporaryDirectory() as td:
            root = Path(td)
            _write_brand_manifest(root, "acme", _valid_manifest("acme"))

            # Document fallback when explicit brand is None
            from_doc = resolve_brand(None, document={"brand": "acme"}, repo_root=root)
            self.assertEqual(from_doc.brand_id, "acme")

            # Explicit override wins over document['brand']
            overridden = resolve_brand("studio-default", document={"brand": "acme"}, repo_root=root)
            self.assertEqual(overridden.brand_id, "studio-default")

            # Passing preloaded BrandGuardrails returns the exact same instance
            self.assertIs(resolve_brand(from_doc, document={"brand": "studio-default"}, repo_root=root), from_doc)

            # Named preset lookup works without a BrandGuardrails instance
            self.assertEqual(resolve_loudness_spec(override_profile="netflix").target_lufs, -27.0)

            # Pre-render blueprint format validation flags resolution and FPS mismatches
            ok = validate_blueprint_format({"width": 1920, "height": 1080, "fps": 30}, from_doc)
            self.assertEqual(ok, [])
            bad = validate_blueprint_format({"width": 1080, "height": 1920, "fps": 60}, from_doc)
            self.assertEqual(
                {f["rule"] for f in bad},
                {"BRAND_FORMAT_RESOLUTION_MISMATCH", "BRAND_FORMAT_FPS_MISMATCH"},
            )
            bool_bad = validate_blueprint_format({"width": True, "height": 1080, "fps": False}, from_doc)
            self.assertEqual(
                {f["rule"] for f in bool_bad},
                {"BRAND_FORMAT_RESOLUTION_MISMATCH", "BRAND_FORMAT_FPS_MISMATCH"},
            )
            self.assertEqual(validate_blueprint_format({"width": 1080, "height": 1920, "fps": 60}, overridden), [])

    def test_schema_validator_reads_json_schemas_directly_with_zero_drift(self) -> None:
        from studio.pipeline.schema_validator import SchemaValidationError, validate_against_schema

        # Validating against a modified schema in a temp dir immediately changes enforcement (zero hardcoded drift)
        with tempfile.TemporaryDirectory() as td:
            schema_dir = Path(td)
            custom_schema = {
                "$schema": "https://json-schema.org/draft/2020-12/schema",
                "type": "object",
                "additionalProperties": False,
                "required": ["version", "mode", "tags"],
                "properties": {
                    "version": {"type": "integer", "const": 1},
                    "mode": {"type": "string", "enum": ["a", "b"]},
                    "tags": {
                        "type": "array",
                        "minItems": 1,
                        "uniqueItems": True,
                        "items": {"type": "string", "pattern": "\\S"},
                    },
                },
            }
            (schema_dir / "custom.schema.json").write_text(json.dumps(custom_schema), encoding="utf-8")

            validate_against_schema({"version": 1, "mode": "a", "tags": ["x"]}, "custom.schema.json", schema_dir=schema_dir)
            # Bool True must never match integer const 1
            with self.assertRaises(SchemaValidationError):
                validate_against_schema({"version": True, "mode": "a", "tags": ["x"]}, "custom.schema.json", schema_dir=schema_dir)
            # Duplicate items rejected by uniqueItems
            with self.assertRaises(SchemaValidationError):
                validate_against_schema({"version": 1, "mode": "a", "tags": ["x", "x"]}, "custom.schema.json", schema_dir=schema_dir)
            # Whitespace-only rejected by pattern \S
            with self.assertRaises(SchemaValidationError):
                validate_against_schema({"version": 1, "mode": "a", "tags": ["   "]}, "custom.schema.json", schema_dir=schema_dir)

            # Sibling $ref resolves across schema files in the same directory
            (schema_dir / "alias.schema.json").write_text(
                json.dumps({"$schema": "https://json-schema.org/draft/2020-12/schema", "$ref": "custom.schema.json"}),
                encoding="utf-8",
            )
            validate_against_schema({"version": 1, "mode": "a", "tags": ["x"]}, "alias.schema.json", schema_dir=schema_dir)
            with self.assertRaises(SchemaValidationError):
                validate_against_schema({"version": 1}, "alias.schema.json", schema_dir=schema_dir)


if __name__ == "__main__":
    unittest.main()
