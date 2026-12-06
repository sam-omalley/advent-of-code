import re


def parse(text):
    return re.findall(r"\[([^\]]+)\]", text)


def press(v, b):
    s = str(v)
    if b == "oct":
        return int(oct(v)[2:])
    if b == "bksp":
        return int(s[:-1]) if len(s) > 1 else 0
    if b.startswith("*"):
        return v * int(b[1:])
    if b.startswith("/"):
        return v // int(b[1:])
    if "->" in b:
        a, c = b.split("->")
        return int(s.replace(a, c))
    return int(b) if v == 0 else int(s + b)  # append (replaces a lone 0)


def part1(text, presses=3):
    buttons = parse(text)
    seen = {0}
    frontier = {0}
    for _ in range(presses):
        frontier = {press(v, b) for v in frontier for b in buttons}
        seen |= frontier
    return sum(seen)


def part2(text, limit=9999):
    buttons = parse(text)
    seen = {0}
    stack = [0]
    while stack:
        v = stack.pop()
        for b in buttons:
            n = press(v, b)
            if n > limit:
                n = v  # button does nothing
            if n not in seen:
                seen.add(n)
                stack.append(n)
    return sum(seen)
