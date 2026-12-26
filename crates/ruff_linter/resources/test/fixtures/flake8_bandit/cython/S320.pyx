# suspicious-lxml-etree-usage in various contexts

from lxml import etree

# Python baseline
def py_fn():
    etree.parse("data.xml")  # S320

# cdef function
cdef void c_fn():
    etree.parse("data.xml")  # S320

# cpdef function
cpdef void cp_fn():
    etree.parse("data.xml")  # S320

# cdef class with method
cdef class MyClass:
    def method(self):
        etree.parse("data.xml")  # S320

# Negative
def ok_fn():
    x = 1
