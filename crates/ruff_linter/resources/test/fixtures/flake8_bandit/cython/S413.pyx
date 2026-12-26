# suspicious-pycrypto-import in various contexts

# Python baseline
def py_fn():
    import Crypto.Hash  # S413

# cdef function
cdef void c_fn():
    import Crypto.Hash  # S413

# cpdef function
cpdef void cp_fn():
    import Crypto.Hash  # S413

# cdef class with method
cdef class MyClass:
    def method(self):
        import Crypto.Hash  # S413

# Negative
def ok_fn():
    import os
