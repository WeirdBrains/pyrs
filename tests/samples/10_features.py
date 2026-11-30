# decorators, closures, super chains, metaclasses, dataclasses, literals
import functools

def deco(f):
    @functools.wraps(f)
    def wrapper(*a, **k):
        print("calling", f.__name__)
        return f(*a, **k)
    return wrapper

@deco
def add(a, b):
    "adds"
    return a + b

print(add(2, 3), add.__name__, add.__doc__, add.__wrapped__.__name__)

def outer():
    x = 1
    def mid():
        def inner():
            return x + 1
        return inner()
    x = 10
    return mid()
print(outer())

class A:
    def who(self):
        return "A"
class B(A):
    def who(self):
        return "B>" + super().who()
class C(B):
    def who(self):
        return "C>" + super().who()
    def cls(self):
        return __class__.__name__
print(C().who(), C().cls())
print("%s is %d years, %.2f%%" % ("Bob", 30, 12.345))
results = []
for i in range(6):
    try:
        if i % 2:
            raise ValueError(i)
        results.append(i)
    except ValueError:
        continue
    finally:
        results.append("f")
print(results)
def calls():
    log = []
    def f(v):
        log.append(v)
        return v
    r = f(1) < f(2) < f(0) < f(3)
    return r, log
print(calls())
try:
    print([1 / x for x in [1, 0]])
except ZeroDivisionError as e:
    print("zde", e)
class Meta(type):
    def __new__(mcls, name, bases, ns):
        ns["tag"] = name.lower()
        return super().__new__(mcls, name, bases, ns)
class Tagged(metaclass=Meta):
    pass
print(Tagged.tag, type(Tagged).__name__)
import dataclasses
@dataclasses.dataclass
class P:
    x: int
    y: int = 0
print(P(1), P(1, 2) == P(1, 2))
x = [3, 1, 2]
x.sort(reverse=True)
print(x, sorted(x, key=lambda v: -v), "-".join(map(str, x)))
print({**{"a": 1}, "b": 2}, [*range(3), *"ab"], (*x,))
def gen_like(n):
    return [i * i for i in range(n)]
print(sum(gen_like(5)), any(v > 10 for v in gen_like(5)), all([]))
print(type(None).__name__, int.__name__, str(b"hi"), bytes([65, 66]), b"ab" + b"c")
print(1_000_000, 0x10, 0o17, 0b101, 1e3, 3j * 2, 99999999999999999999 + 1)
print(isinstance(add, type(outer)), callable(add))
class WithSlots:
    __slots__ = ("a",)
    def __init__(self):
        self.a = 1
print(WithSlots().a)
