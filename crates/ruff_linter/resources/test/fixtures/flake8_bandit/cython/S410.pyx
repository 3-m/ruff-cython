# suspicious-lxml-import in various contexts

# Python baseline
def py_fn():
    import lxml  # S410

# cdef function
cdef void c_fn():
    import lxml  # S410

# cpdef function
cpdef void cp_fn():
    import lxml  # S410

# cdef class with method
cdef class MyClass:
    def method(self):
        import lxml  # S410

# Negative
def ok_fn():
    import os
