# Python baseline: multiple startswith calls
msg = "Hello, world!"
if msg.startswith("Hello") or msg.startswith("Hi"):  # PIE810
    print("Greetings!")

# cdef scope: bytes string with startswith
cdef bytes data = b"test"
if data.startswith(b"te") or data.startswith(b"to"):  # PIE810
    pass

# cdef scope: multiple endswith
cdef object s = "filename.txt"
if s.endswith(".py") or s.endswith(".pyx"):  # PIE810
    pass

# cdef function: string in cdef function
cdef bint check_prefix(bytes b):
    if b.startswith(b"pre1") or b.startswith(b"pre2"):  # PIE810
        return True
    return False

# Negative: single startswith (should not fire)
if msg.startswith("Hello"):
    pass

# Negative: different objects (should not fire)
a = "test"
b = "other"
if a.startswith("t") or b.startswith("o"):
    pass

# cpdef function
cpdef bint cp_check(bytes b):
    if b.startswith(b"a") or b.startswith(b"b"):  # PIE810
        return True
    return False

# cdef class - startswith in method
cdef class CythonClass:
    cpdef bint check(self, bytes b):
        if b.startswith(b"x") or b.startswith(b"y"):  # PIE810
            return True
        return False


