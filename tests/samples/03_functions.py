# closures, defaults, *args/**kwargs, lambdas, comprehensions, recursion
def make_counter(start=0):
    count = start
    def inc(step=1):
        nonlocal count
        count += step
        return count
    return inc

c = make_counter(10)
print(c(), c(), c(5))

def describe(a, b=2, *rest, key="k", **extra):
    return f"a={a} b={b} rest={rest} key={key} extra={sorted(extra.items())}"

print(describe(1))
print(describe(1, 3, 4, 5, key="z", flag=True, other=None))
args = [9, 8]
kw = {"key": "from-dict"}
print(describe(*args, **kw))

def fib(n):
    return n if n < 2 else fib(n - 1) + fib(n - 2)

print([fib(i) for i in range(15)])
squares = {i: i * i for i in range(6) if i % 2 == 0}
print(squares, {x % 3 for x in range(10)}, sum(x * x for x in range(10)))
pairs = [(x, y) for x in range(3) for y in range(x)]
print(pairs)
words = ["banana", "Apple", "cherry", "date"]
print(sorted(words, key=lambda w: w.lower()), max(words, key=len))
adders = [lambda v, i=i: v + i for i in range(3)]
print([f(10) for f in adders])
late = [lambda: i for i in range(3)]
print([f() for f in late])
print(list(map(lambda x: x * 2, filter(lambda x: x > 2, range(6)))))

def compose(*fs):
    def run(x):
        for f in reversed(fs):
            x = f(x)
        return x
    return run

print(compose(str, lambda x: x + 1, abs)(-41))
total = 0
def add_global(v):
    global total
    total += v
for v in range(5):
    add_global(v)
print("total", total)

def kwonly(*, a, b=5):
    return a * b
print(kwonly(a=3), kwonly(b=2, a=4))
try:
    kwonly(1)
except TypeError as e:
    print("TypeError:", e)
try:
    describe()
except TypeError as e:
    print("TypeError:", e)
print(fib.__name__, make_counter.__name__, (lambda: 0).__name__)
if (n := len(words)) > 3:
    print("walrus", n)
