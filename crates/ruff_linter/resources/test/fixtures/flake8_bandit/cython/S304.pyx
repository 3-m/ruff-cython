# suspicious-insecure-cipher-usage in various contexts

from Crypto.Cipher import DES

# Python baseline
def py_fn():
    DES.new(b"12345678")  # S304

# cdef function
cdef void c_fn():
    DES.new(b"12345678")  # S304

# cpdef function
cpdef void cp_fn():
    DES.new(b"12345678")  # S304

# cdef class with method
cdef class MyClass:
    def method(self):
        DES.new(b"12345678")  # S304

# Negative
def ok_fn():
    x = 1
