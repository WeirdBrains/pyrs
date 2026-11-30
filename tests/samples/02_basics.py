# strings, arithmetic, control flow
def fizzbuzz(n):
    out = []
    for i in range(1, n + 1):
        if i % 15 == 0:
            out.append("FizzBuzz")
        elif i % 3 == 0:
            out.append("Fizz")
        elif i % 5 == 0:
            out.append("Buzz")
        else:
            out.append(str(i))
    return out

print(" ".join(fizzbuzz(20)))
x = 7
while x != 1:
    x = x // 2 if x % 2 == 0 else 3 * x + 1
    print(x, end=" ")
print()
print(2 ** 100, -7 // 2, -7 % 3, 7 / 2, 1e300 * 10, 0.1 + 0.2)
print(10 < 20 <= 20 > 5, 1 < 2 > 3, "abc" < "abd")
s = "Hello, World"
print(s.upper(), s[::-1], s[7:], s.split(", "), len(s), s.find("World"))
print(repr("quote's"), f"{3.14159:.2f}|{42:08b}|{'x':^5}|{x!r}", f"{x=}")
print(not 0, not "", 3 and 4, 0 or "default", None is None, 1 in [1, 2])
for i, ch in enumerate("abc", start=1):
    print(i, ch, sep=":", end=";")
print()
n = 0
for i in range(10):
    if i == 3:
        continue
    if i == 7:
        break
    n += i
else:
    n = -1
print("n =", n)
for i in range(3):
    pass
else:
    print("for-else ran")
big = 1
for i in range(1, 30):
    big *= i
print(big, hex(255), int("ff", 16), round(2.675, 2), abs(-3), divmod(17, 5))
