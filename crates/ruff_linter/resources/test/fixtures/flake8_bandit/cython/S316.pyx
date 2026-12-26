# suspicious-xml-expat-builder-usage in various contexts

from xml.dom import expatbuilder

# Python baseline
def py_fn():
    expatbuilder.parse("data.xml")  # S316

# cdef function
cdef void c_fn():
    expatbuilder.parse("data.xml")  # S316

# cpdef function
cpdef void cp_fn():
    expatbuilder.parse("data.xml")  # S316

# cdef class with method
cdef class MyClass:
    def method(self):
        expatbuilder.parse("data.xml")  # S316

# Negative
def ok_fn():
    x = 1
