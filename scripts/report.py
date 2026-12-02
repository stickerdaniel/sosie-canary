import json
import sys


def load(path):
    with open(path, encoding="utf-8") as handle:
        return json.load(handle)


def total(rows):
    result = 0
    for row in rows:
        result += int(row["amount"])
    return result


def render(rows):
    lines = [f"{row['name']}: {row['amount']}" for row in rows]
    return "\n".join(lines)


def main():
    rows = load(sys.argv[1])
    print(render(rows))
    print("rows", len(rows))
    print(f"total: {total(rows)}")


if __name__ == "__main__":
    main()
