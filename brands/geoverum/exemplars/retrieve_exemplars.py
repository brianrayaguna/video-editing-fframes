#!/usr/bin/env python3
"""Retrieve matching Geoverum motion-strip exemplars for a narrative beat (Moodio 5-axis + SkillPE lookup)."""

from __future__ import annotations

import argparse
import json
from pathlib import Path


def score_exemplar(ex: dict, query_terms: list[str], text_plane: str | None) -> int:
    if text_plane and ex["cinema_axes"].get("text_plane") != text_plane:
        return -1
    blob = " ".join(
        [
            ex["id"],
            ex["title"],
            " ".join(ex["cinema_axes"].get("narrative_intent", [])),
            ex["cinema_axes"].get("camera_regime", ""),
            ex["cinema_axes"].get("entrance_exit_grammar", ""),
            ex["cinema_axes"].get("block_mechanic", ""),
            " ".join(ex.get("when_to_use", [])),
            " ".join(ex.get("creative_variants", [])),
        ]
    ).lower()
    return sum(2 if t in ex["id"].lower() else (1 if t in blob else 0) for t in query_terms)


def main() -> None:
    parser = argparse.ArgumentParser(description="Retrieve Geoverum motion-strip exemplars for a story beat.")
    parser.add_argument("query", nargs="*", help="Keywords describing the narrative beat (e.g. 'historical decree 1963').")
    parser.add_argument("--text-plane", choices=["map_surface_3d", "anchored_callout", "screen_hero"], default=None)
    parser.add_argument("--top", type=int, default=3)
    parser.add_argument("--manifest", type=Path, default=Path("brands/geoverum/exemplars/manifest.json"))
    args = parser.parse_args()

    data = json.loads(args.manifest.read_text(encoding="utf-8"))
    terms = [t.lower() for t in args.query if t.strip()]
    ranked = []
    for ex in data["exemplars"]:
        sc = score_exemplar(ex, terms, args.text_plane) if terms else (1 if not args.text_plane or ex["cinema_axes"]["text_plane"] == args.text_plane else -1)
        if sc >= 0:
            ranked.append((sc, ex))
    ranked.sort(key=lambda x: x[0], reverse=True)

    results = [
        {
            "id": ex["id"],
            "title": ex["title"],
            "strip_path": ex["strip_path"],
            "kit_primitive": ex["kit_primitive"],
            "text_plane": ex["cinema_axes"]["text_plane"],
            "entrance_exit_grammar": ex["cinema_axes"]["entrance_exit_grammar"],
            "when_to_use": ex["when_to_use"],
            "when_not_to_use": ex["when_not_to_use"],
            "creative_variants": ex["creative_variants"],
        }
        for _, ex in ranked[: args.top]
    ]
    print(json.dumps(results, indent=2, ensure_ascii=False))


if __name__ == "__main__":
    main()
