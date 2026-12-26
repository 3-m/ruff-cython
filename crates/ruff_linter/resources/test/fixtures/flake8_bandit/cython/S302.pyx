# suspicious-marshal-usage in various contexts

import marshal

# Python baseline
def py_fn():
    data = b"x"
    marshal.loads(data)  # S302

# cdef function
cdef void c_fn():
    data = b"x"
    marshal.loads(data)  # S302

# cpdef function
cpdef void cp_fn():
    data = b"x"
    marshal.loads(data)  # S302

# cdef class with method
cdef class MyClass:
    def method(self):
        data = b"x"
        marshal.loads(data)  # S302

# Negative
def ok_fn():
    marshal.dumps("x")
