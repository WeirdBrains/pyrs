# try/except/else/finally, custom exceptions, raise from, with
class AppError(Exception):
    def __init__(self, code, msg):
        super().__init__(msg)
        self.code = code


def risky(n):
    if n == 0:
        raise ValueError("zero")
    if n == 1:
        raise AppError(42, "app failed")
    if n == 2:
        return 1 / 0
    return n * 10


for n in range(5):
    try:
        r = risky(n)
    except ValueError as e:
        print("ValueError", e)
    except AppError as e:
        print("AppError", e.code, e)
    except (ZeroDivisionError, KeyError) as e:
        print(type(e).__name__, e)
    else:
        print("ok", r)
    finally:
        print("finally", n)


def with_finally():
    for i in range(3):
        try:
            if i == 1:
                return "returned at 1"
        finally:
            print("cleanup", i)


print(with_finally())

try:
    try:
        {}["missing"]
    except KeyError as e:
        raise RuntimeError("wrapped") from e
except RuntimeError as e:
    print("caught", e, "cause:", repr(e.__cause__))

try:
    try:
        int("x")
    except ValueError:
        raise TypeError("during handling")
except TypeError as e:
    print("context:", type(e.__context__).__name__)


class Resource:
    def __init__(self, name):
        self.name = name

    def __enter__(self):
        print("enter", self.name)
        return self

    def __exit__(self, et, ev, tb):
        print("exit", self.name, et.__name__ if et else None)
        return et is KeyError


with Resource("a") as r1, Resource("b") as r2:
    print("inside", r1.name, r2.name)

with Resource("suppress"):
    raise KeyError("gone")
print("after suppressed")

try:
    with Resource("propagate"):
        raise ValueError("kept")
except ValueError as e:
    print("propagated", e)

count = 0
while True:
    try:
        count += 1
        if count < 3:
            continue
        break
    finally:
        print("loop finally", count)

try:
    assert 1 + 1 == 3, "math is broken"
except AssertionError as e:
    print("assert:", e)

try:
    undefined_name
except NameError as e:
    print("NameError:", e)


def unbound():
    try:
        print(later)
    except UnboundLocalError as e:
        print("UnboundLocalError:", e)
    later = 1


unbound()
try:
    raise
except RuntimeError as e:
    print("bare raise:", e)
