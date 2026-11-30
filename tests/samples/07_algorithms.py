# small algorithms: sieve, sort, matrix, string building, unpacking
def sieve(n):
    is_p = [True] * (n + 1)
    is_p[0] = is_p[1] = False
    for i in range(2, int(n ** 0.5) + 1):
        if is_p[i]:
            for j in range(i * i, n + 1, i):
                is_p[j] = False
    return [i for i, p in enumerate(is_p) if p]


def quicksort(xs):
    if len(xs) <= 1:
        return xs
    pivot, *rest = xs
    return quicksort([x for x in rest if x < pivot]) + [pivot] + quicksort([x for x in rest if x >= pivot])


def matmul(a, b):
    return [[sum(x * y for x, y in zip(row, col)) for col in zip(*b)] for row in a]


def collatz_len(n, cache={1: 1}):
    if n not in cache:
        cache[n] = 1 + collatz_len(n // 2 if n % 2 == 0 else 3 * n + 1)
    return cache[n]


primes = sieve(100)
print(len(primes), primes[-5:])
print(quicksort([5, 3, 9, 1, 5, 0, -2, 8]))
print(matmul([[1, 2], [3, 4]], [[5, 6], [7, 8]]))
best = max(range(1, 10000), key=collatz_len)
print(best, collatz_len(best))
first, *middle, last = range(10)
print(first, middle, last)
(a, b), c = (1, 2), 3
print(a, b, c)
a, b = b, a
print(a, b)
grid = [[0] * 3 for _ in range(3)]
grid[1][2] = 5
print(grid, grid[1][-1], [row[:] for row in grid][2])
nums = list(range(20))
print(nums[::3], nums[-3:], nums[5:1:-1])
del nums[::2]
print(nums)
s = set("hello") | {"z"}
print(sorted(s), sorted(s & set("world")), sorted(s - set("lo")))
print(sorted({"b": 1, "a": 2}), list(zip("ab", [1, 2], strict=True)))
acc = []
i = 0
while i < 5:
    acc.append(str(i) * i)
    i += 1
print("|".join(acc))
print(*[1, 2, 3], sep="-")
