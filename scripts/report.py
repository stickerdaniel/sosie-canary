import json
import sys


def load(path):
    with open(path) as handle:
        return json.load(handle)


def total(rows):
    result = 0
    for row in rows:
        result += row["amount"]
    return result


def render(rows):
    lines = []
    for row in rows:
        lines.append(f"{row['name']}: {row['amount']}")
    return "\n".join(lines)


def main():
    rows = load(sys.argv[1])
    print(render(rows))
    print("total", total(rows))


if __name__ == "__main__":
    main()
