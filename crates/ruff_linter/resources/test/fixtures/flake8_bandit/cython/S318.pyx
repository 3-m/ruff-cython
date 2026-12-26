# suspicious-xml-minidom-usage in various contexts

from xml.dom import minidom

# Python baseline
def py_fn():
    minidom.parse("data.xml")  # S318

# cdef function
cdef void c_fn():
    minidom.parse("data.xml")  # S318

# cpdef function
cpdef void cp_fn():
    minidom.parse("data.xml")  # S318

# cdef class with method
cdef class MyClass:
    def method(self):
        minidom.parse("data.xml")  # S318

# Negative
def ok_fn():
    x = 1
