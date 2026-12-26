# suspicious-insecure-hash-usage in various contexts

from Crypto.Hash import MD5

# Python baseline
def py_fn():
    MD5.new()  # S303

# cdef function
cdef void c_fn():
    MD5.new()  # S303

# cpdef function
cpdef void cp_fn():
    MD5.new()  # S303

# cdef class with method
cdef class MyClass:
    def method(self):
        MD5.new()  # S303

# Negative
def ok_fn():
    x = 1
