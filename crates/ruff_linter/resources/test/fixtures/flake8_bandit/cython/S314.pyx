# suspicious-xml-element-tree-usage in various contexts

import xml.etree.ElementTree as element_tree

# Python baseline
def py_fn():
    element_tree.parse("data.xml")  # S314

# cdef function
cdef void c_fn():
    element_tree.parse("data.xml")  # S314

# cpdef function
cpdef void cp_fn():
    element_tree.parse("data.xml")  # S314

# cdef class with method
cdef class MyClass:
    def method(self):
        element_tree.parse("data.xml")  # S314

# Negative
def ok_fn():
    x = 1
