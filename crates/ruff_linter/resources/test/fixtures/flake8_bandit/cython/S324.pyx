# hashlib-insecure-hash-function in various contexts

import hashlib

# Python baseline
def py_fn():
    hashlib.new("md5")  # S324

# cdef function
cdef void c_fn():
    hashlib.new("md5")  # S324

# cpdef function
cpdef void cp_fn():
    hashlib.new("md5")  # S324

# cdef class with method
cdef class MyClass:
    def method(self):
        hashlib.new("md5")  # S324

# Negative
def ok_fn():
    hashlib.new("sha256")
