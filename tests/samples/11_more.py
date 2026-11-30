# dataclasses/enum/typing, finally overrides, private names, misc builtins
import sys
from dataclasses import dataclass, field
from typing import Optional, List
from enum import Enum

class Color(Enum):
    RED = 1
    GREEN = 2

@dataclass
class Node:
    val: int
    next: Optional["Node"] = None
    tags: List[str] = field(default_factory=list)

n = Node(1, Node(2))
print(n.next.val, n.tags, Color.RED, Color(2).name, list(Color))

def f():
    try:
        return "try"
    finally:
        print("finally runs")
print(f())

def g():
    try:
        return 1
    finally:
        return 2
print(g())

def deep(n):
    return 0 if n == 0 else 1 + deep(n - 1)
print(deep(500))

class Secret:
    def __init__(self):
        self.__hidden = 42
    def reveal(self):
        return self.__hidden
s = Secret()
print(s.reveal(), hasattr(s, "_Secret__hidden"))
print("err line", file=sys.stderr)
if __name__ == "__main__":
    print("main guard ok")
data = sys.stdin.read() if False else ""
x = 5
del x
try:
    x
except NameError as e:
    print(e)
def annotated(a: int, b: str = "q") -> str:
    return b * a
print(annotated(3))
print(sorted([("b", 2), ("a", 2), ("c", 1)], key=lambda t: (t[1], t[0])))
print(str.join(",", ["a", "b"]), "{} and {}".format(1, [2]), "x".center(5, "*"))
nested = {"a": [1, {"b": (2, 3)}]}
print(nested["a"][1]["b"][-1])
i = 0
while True:
    i += 1
    if i > 100:
        break
print(i)
class Counter:
    count = 0
    def __init__(self):
        Counter.count += 1
        type(self).count += 0
for _ in range(3):
    Counter()
print(Counter.count)
def default_mut(v, acc=[]):
    acc.append(v)
    return acc
default_mut(1)
print(default_mut(2))
print(int.from_bytes(b"\x01\x00", "big"), (255).to_bytes(2, "little"), float("inf") > 1e308)
print(max([], default="empty"), min(3, 1, 2), sum([0.1] * 10), round(0.5), round(1.5))
