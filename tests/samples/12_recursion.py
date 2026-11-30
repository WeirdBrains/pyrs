# deep recursion and RecursionError instead of a native stack overflow
def deep(n):
    return 0 if n == 0 else 1 + deep(n - 1)
print(deep(900))
try:
    deep(10**6)
except RecursionError as e:
    print("RecursionError", type(e).__name__)
