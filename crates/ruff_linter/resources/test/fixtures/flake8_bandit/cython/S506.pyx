# unsafe-yaml-load in various contexts

import yaml

# Python baseline
def py_fn():
    yaml.load("{}")  # S506

# cdef function
cdef void c_fn():
    yaml.load("{}")  # S506

# cpdef function
cpdef void cp_fn():
    yaml.load("{}")  # S506

# cdef class with method
cdef class MyClass:
    def method(self):
        yaml.load("{}")  # S506

# Negative
def ok_fn():
    yaml.load("{}", Loader=yaml.SafeLoader)
