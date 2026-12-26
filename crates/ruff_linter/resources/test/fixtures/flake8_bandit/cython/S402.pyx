# suspicious-ftplib-import in various contexts

# Python baseline
def py_fn():
    import ftplib  # S402

# cdef function
cdef void c_fn():
    import ftplib  # S402

# cpdef function
cpdef void cp_fn():
    import ftplib  # S402

# cdef class with method
cdef class MyClass:
    def method(self):
        import ftplib  # S402

# Negative
def ok_fn():
    import os
