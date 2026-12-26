# unsafe-markup-use in various contexts

from markupsafe import Markup

# Python baseline
def py_fn():
    value = "<b>unsafe</b>"
    Markup(value)  # S704

# cdef function
cdef void c_fn():
    value = "<b>unsafe</b>"
    Markup(value)  # S704

# cpdef function
cpdef void cp_fn():
    value = "<b>unsafe</b>"
    Markup(value)  # S704

# cdef class with method
cdef class MyClass:
    def method(self):
        value = "<b>unsafe</b>"
        Markup(value)  # S704

# Negative
def ok_fn():
    Markup("<b>safe</b>")
