# a tour of pure-Python and native stdlib modules
import json
import re
import string
import functools
import itertools
import collections
from collections import Counter, defaultdict, namedtuple, OrderedDict, deque
from functools import reduce, lru_cache, partial
import operator
import textwrap
import heapq
import bisect
import math
import random
import datetime

data = {"name": "pyrs", "tags": ["rust", "python"], "n": 3, "ok": True, "none": None}
text = json.dumps(data, sort_keys=True)
print(text, json.loads(text) == data)
print(re.findall(r"\d+", "a1b22c333"), re.sub(r"(\w+)@(\w+)", r"\2 at \1", "me@home"))
m = re.match(r"(?P<word>[a-z]+)-(?P<num>\d+)", "item-42")
print(m.group("word"), int(m.group("num")) + 1)
print(string.ascii_lowercase[:5], string.capwords("hello big world"))
print(Counter("mississippi").most_common(2))
dd = defaultdict(list)
for k, v in [("a", 1), ("b", 2), ("a", 3)]:
    dd[k].append(v)
print(dict(dd))
Point = namedtuple("Point", ["x", "y"])
p = Point(3, 4)
print(p, p.x + p.y, p._replace(x=10))
print(reduce(operator.mul, range(1, 8)), list(itertools.accumulate([1, 2, 3, 4])))
print(list(itertools.permutations("abc", 2))[:4], list(itertools.chain([1], (2, 3))))
print(list(itertools.islice(itertools.count(5, 5), 4)))


@lru_cache(maxsize=None)
def ways(n):
    return 1 if n <= 1 else ways(n - 1) + ways(n - 2)


print(ways(80), ways.cache_info().hits > 0)
double = partial(operator.mul, 2)
print(double(21))
print(textwrap.fill("the quick brown fox jumps over the lazy dog", width=16))
h = [5, 1, 8, 3, 2]
heapq.heapify(h)
print([heapq.heappop(h) for _ in range(3)], bisect.bisect_left([1, 3, 5, 7], 5))
dq = deque([1, 2, 3], maxlen=4)
dq.appendleft(0)
dq.append(4)
print(list(dq), OrderedDict(a=1, b=2))
random.seed(1234)
print(sorted(random.sample(range(100), 5)))
print(math.factorial(20), math.isclose(math.sin(math.pi), 0, abs_tol=1e-12), math.comb(10, 3))
d = datetime.date(2026, 11, 30)
print(d.isoformat(), d.weekday(), (d + datetime.timedelta(days=1)).strftime("%Y/%m/%d"))
print(functools.reduce(lambda a, b: a + b, ["x", "y", "z"]))
