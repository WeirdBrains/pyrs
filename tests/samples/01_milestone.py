"""Milestone program: a def, a loop and an import."""
import math


def hypot_table(n):
    rows = []
    for a in range(1, n + 1):
        for b in range(a, n + 1):
            c = math.sqrt(a * a + b * b)
            if c == int(c):
                rows.append((a, b, int(c)))
    return rows


total = 0
for a, b, c in hypot_table(30):
    total += c
    print(f"{a:>3} {b:>3} {c:>3}  perimeter={a + b + c}")
print("triples:", len(hypot_table(30)), "sum of c:", total)
print(__doc__)
print("pi ~", round(math.pi, 6), "e ~", f"{math.e:.4f}", "gcd:", math.gcd(84, 36))
