# suspicious-xml-c-element-tree-usage in various contexts

import xml.etree.cElementTree as c_element_tree

# Python baseline
def py_fn():
    c_element_tree.parse("data.xml")  # S313

# cdef function
cdef void c_fn():
    c_element_tree.parse("data.xml")  # S313

# cpdef function
cpdef void cp_fn():
    c_element_tree.parse("data.xml")  # S313

# cdef class with method
cdef class MyClass:
    def method(self):
        c_element_tree.parse("data.xml")  # S313

# Negative
def ok_fn():
    x = 1
