# jinja2-autoescape-false in various contexts

import jinja2

# Python baseline
def py_fn():
    jinja2.Environment(autoescape=False)  # S701

# cdef function
cdef void c_fn():
    jinja2.Environment(autoescape=False)  # S701

# cpdef function
cpdef void cp_fn():
    jinja2.Environment(autoescape=False)  # S701

# cdef class with method
cdef class MyClass:
    def method(self):
        jinja2.Environment(autoescape=False)  # S701

# Negative
def ok_fn():
    jinja2.Environment(autoescape=True)
