#!/usr/bin/env python3

import argparse
import json
from pathlib import Path

from PIL import Image, ImageChops


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("baseline", type=Path)
    parser.add_argument("actual", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--threshold", type=float, default=0.02)
    parser.add_argument("--regions-json", default="{}")
    args = parser.parse_args()

    baseline = Image.open(args.baseline).convert("RGB")
    actual = Image.open(args.actual).convert("RGB")
    if baseline.size != actual.size:
        print(
            json.dumps(
                {
                    "match": False,
                    "dimensionMismatch": {
                        "baseline": list(baseline.size),
                        "actual": list(actual.size),
                    },
                    "differentPixels": None,
                    "totalPixels": None,
                    "mismatchPercentage": None,
                }
            )
        )
        return

    difference = ImageChops.difference(baseline, actual)
    channels = difference.split()
    maximum = ImageChops.lighter(ImageChops.lighter(channels[0], channels[1]), channels[2])
    cutoff = max(0, min(255, round(args.threshold * 255)))
    mask = maximum.point(lambda value: 255 if value > cutoff else 0)
    different = mask.histogram()[255]
    total = baseline.width * baseline.height
    region_budgets = json.loads(args.regions_json)
    regions = {}
    for name, bounds in region_budgets.items():
        left, top, right, bottom = bounds
        crop = mask.crop((left, top, right, bottom))
        region_different = crop.histogram()[255]
        region_total = crop.width * crop.height
        regions[name] = {
            "differentPixels": region_different,
            "totalPixels": region_total,
            "mismatchPercentage": (
                region_different / region_total * 100 if region_total else 0
            ),
        }

    dimmed = Image.blend(baseline, Image.new("RGB", baseline.size, (0, 0, 0)), 0.72)
    highlighted = Image.new("RGB", baseline.size, (255, 64, 64))
    composite = Image.composite(highlighted, dimmed, mask)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    composite.save(args.output)

    print(
        json.dumps(
            {
                "match": different == 0,
                "dimensionMismatch": None,
                "differentPixels": different,
                "totalPixels": total,
                "mismatchPercentage": (different / total * 100) if total else 0,
                "regions": regions,
            }
        )
    )


if __name__ == "__main__":
    main()
