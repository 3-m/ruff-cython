# suspicious-ftplib-usage in various contexts

import ftplib

# Python baseline
def py_fn():
    ftplib.FTP("localhost")  # S321

# cdef function
cdef void c_fn():
    ftplib.FTP("localhost")  # S321

# cpdef function
cpdef void cp_fn():
    ftplib.FTP("localhost")  # S321

# cdef class with method
cdef class MyClass:
    def method(self):
        ftplib.FTP("localhost")  # S321

# Negative
def ok_fn():
    x = 1
