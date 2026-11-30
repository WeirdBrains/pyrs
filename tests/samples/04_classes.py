# classes, inheritance, super(), dunders, properties, class/static methods
class Vec:
    """A 2D vector."""
    dims = 2

    def __init__(self, x, y):
        self.x = x
        self.y = y

    def __add__(self, other):
        return Vec(self.x + other.x, self.y + other.y)

    def __mul__(self, k):
        return Vec(self.x * k, self.y * k)

    def __eq__(self, other):
        return isinstance(other, Vec) and (self.x, self.y) == (other.x, other.y)

    def __repr__(self):
        return f"Vec({self.x}, {self.y})"

    def __iter__(self):
        return iter((self.x, self.y))

    @property
    def norm2(self):
        return self.x ** 2 + self.y ** 2

    @classmethod
    def zero(cls):
        return cls(0, 0)

    @staticmethod
    def dot(a, b):
        return a.x * b.x + a.y * b.y


v = Vec(1, 2) + Vec(3, 4) * 2
print(v, v.norm2, Vec.zero(), Vec.dot(v, Vec(1, 1)), Vec(1, 2) == Vec(1, 2), list(v))
print(Vec.__doc__, Vec.dims, type(v).__name__, isinstance(v, Vec))
x, y = v
print(x, y)


class Animal:
    sound = "..."

    def __init__(self, name):
        self.name = name

    def speak(self):
        return f"{self.name} says {self.sound}"

    def __str__(self):
        return f"<{type(self).__name__} {self.name}>"


class Dog(Animal):
    sound = "woof"

    def __init__(self, name, tricks=()):
        super().__init__(name)
        self.tricks = list(tricks)

    def speak(self):
        base = super().speak()
        return base + (" and knows " + ", ".join(self.tricks) if self.tricks else "")


class Puppy(Dog):
    sound = "yip"


for a in [Animal("generic"), Dog("Rex", ["sit", "roll"]), Puppy("Bit")]:
    print(a, "->", a.speak())
print(Puppy.__mro__[1].__name__, issubclass(Puppy, Animal), Dog.__qualname__)


class Stack:
    def __init__(self):
        self._items = []

    def push(self, item):
        self._items.append(item)
        return self

    def pop(self):
        if not self._items:
            raise IndexError("pop from empty stack")
        return self._items.pop()

    def __len__(self):
        return len(self._items)

    def __bool__(self):
        return bool(self._items)

    def __getitem__(self, i):
        return self._items[i]

    def __contains__(self, item):
        return item in self._items


s = Stack().push(1).push(2).push(3)
print(len(s), s.pop(), 2 in s, s[0], bool(s), bool(Stack()))
counts = {}
for word in "the quick the lazy the end".split():
    counts[word] = counts.get(word, 0) + 1
print(sorted(counts.items(), key=lambda kv: (-kv[1], kv[0])))


def make_class(base):
    class Local(base):
        def hello(self):
            return "local " + self.speak()
    return Local

L = make_class(Dog)
print(L("Ace").hello(), L.__qualname__)
