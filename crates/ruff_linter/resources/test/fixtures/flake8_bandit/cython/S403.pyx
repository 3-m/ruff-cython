# suspicious-pickle-import in various contexts

# Python baseline
def py_fn():
    import pickle  # S403

# cdef function
cdef void c_fn():
    import pickle  # S403

# cpdef function
cpdef void cp_fn():
    import pickle  # S403

# cdef class with method
cdef class MyClass:
    def method(self):
        import pickle  # S403

# Negative
def ok_fn():
    import os
