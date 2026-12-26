# suspicious-telnetlib-import in various contexts

# Python baseline
def py_fn():
    import telnetlib  # S401

# cdef function
cdef void c_fn():
    import telnetlib  # S401

# cpdef function
cpdef void cp_fn():
    import telnetlib  # S401

# cdef class with method
cdef class MyClass:
    def method(self):
        import telnetlib  # S401

# Negative
def ok_fn():
    import os
