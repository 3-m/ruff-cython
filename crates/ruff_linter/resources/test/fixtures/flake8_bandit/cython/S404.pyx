# suspicious-subprocess-import in various contexts

# Python baseline
def py_fn():
    import subprocess  # S404

# cdef function
cdef void c_fn():
    import subprocess  # S404

# cpdef function
cpdef void cp_fn():
    import subprocess  # S404

# cdef class with method
cdef class MyClass:
    def method(self):
        import subprocess  # S404

# Negative
def ok_fn():
    import os
