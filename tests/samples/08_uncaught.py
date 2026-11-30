# an uncaught exception: exit code 1 and the traceback's last line must match
def explode(d):
    return d["missing"]

print("before")
explode({})
print("never")
