# suspicious-pyghmi-import in various contexts

# Python baseline
def py_fn():
    import pyghmi  # S415

# cdef function
cdef void c_fn():
    import pyghmi  # S415

# cpdef function
cpdef void cp_fn():
    import pyghmi  # S415

# cdef class with method
cdef class MyClass:
    def method(self):
        import pyghmi  # S415

# Negative
def ok_fn():
    import os
