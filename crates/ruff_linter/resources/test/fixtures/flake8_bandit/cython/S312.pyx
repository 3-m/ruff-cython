# suspicious-telnet-usage in various contexts

from telnetlib import Telnet

# Python baseline
def py_fn():
    Telnet("localhost", 23)  # S312

# cdef function
cdef void c_fn():
    Telnet("localhost", 23)  # S312

# cpdef function
cpdef void cp_fn():
    Telnet("localhost", 23)  # S312

# cdef class with method
cdef class MyClass:
    def method(self):
        Telnet("localhost", 23)  # S312

# Negative
def ok_fn():
    x = 1
