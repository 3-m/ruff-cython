# mako-templates in various contexts

import mako.template

# Python baseline
def py_fn():
    mako.template.Template("hello")  # S702

# cdef function
cdef void c_fn():
    mako.template.Template("hello")  # S702

# cpdef function
cpdef void cp_fn():
    mako.template.Template("hello")  # S702

# cdef class with method
cdef class MyClass:
    def method(self):
        mako.template.Template("hello")  # S702

# Negative
def ok_fn():
    x = 1
