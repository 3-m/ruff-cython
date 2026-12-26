# suspicious-xml-sax-usage in various contexts

import xml.sax

# Python baseline
def py_fn():
    xml.sax.parse("data.xml", None)  # S317

# cdef function
cdef void c_fn():
    xml.sax.parse("data.xml", None)  # S317

# cpdef function
cpdef void cp_fn():
    xml.sax.parse("data.xml", None)  # S317

# cdef class with method
cdef class MyClass:
    def method(self):
        xml.sax.parse("data.xml", None)  # S317

# Negative
def ok_fn():
    x = 1
