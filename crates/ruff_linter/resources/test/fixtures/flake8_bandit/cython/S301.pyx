# suspicious-pickle-usage in various contexts

import pickle

# Python baseline
def py_fn():
    data = b"x"
    pickle.loads(data)  # S301

# cdef function
cdef void c_fn():
    data = b"x"
    pickle.loads(data)  # S301

# cpdef function
cpdef void cp_fn():
    data = b"x"
    pickle.loads(data)  # S301

# cdef class with method
cdef class MyClass:
    def method(self):
        data = b"x"
        pickle.loads(data)  # S301

# Negative
def ok_fn():
    pickle.dumps("x")
