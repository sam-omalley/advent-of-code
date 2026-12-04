#!/usr/bin/env -S uv run --script
# /// script
# dependencies = ["numpy"]
# ///
import sys
import numpy as np

s = "".join(sys.stdin.read().split())
n = len(s)
a = np.array(list(s))


def pairs(mask):
    f = np.fft.rfft(mask, 2 * n)
    return np.fft.irfft(abs(f) ** 2, 2 * n)[:n].round()


conflict = pairs(a != "?") > sum(pairs(a == c) for c in "roygbv")
print(next(p for p in range(1, n + 1) if not conflict[p::p].any()))
