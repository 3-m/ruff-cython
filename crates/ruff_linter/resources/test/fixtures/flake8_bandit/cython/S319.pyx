# suspicious-xml-pulldom-usage in various contexts

from xml.dom import pulldom

# Python baseline
def py_fn():
    pulldom.parse("data.xml")  # S319

# cdef function
cdef void c_fn():
    pulldom.parse("data.xml")  # S319

# cpdef function
cpdef void cp_fn():
    pulldom.parse("data.xml")  # S319

# cdef class with method
cdef class MyClass:
    def method(self):
        pulldom.parse("data.xml")  # S319

# Negative
def ok_fn():
    x = 1
