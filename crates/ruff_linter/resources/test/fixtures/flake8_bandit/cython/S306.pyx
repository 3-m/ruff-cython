# suspicious-mktemp-usage in various contexts

import tempfile

# Python baseline
def py_fn():
    tempfile.mktemp()  # S306

# cdef function
cdef void c_fn():
    tempfile.mktemp()  # S306

# cpdef function
cpdef void cp_fn():
    tempfile.mktemp()  # S306

# cdef class with method
cdef class MyClass:
    def method(self):
        tempfile.mktemp()  # S306

# Negative
def ok_fn():
    tempfile.NamedTemporaryFile()
