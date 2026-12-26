# suspicious-mark-safe-usage in various contexts

from django.utils.safestring import mark_safe

# Python baseline
def py_fn():
    value = "x"
    mark_safe(value)  # S308

# cdef function
cdef void c_fn():
    value = "x"
    mark_safe(value)  # S308

# cpdef function
cpdef void cp_fn():
    value = "x"
    mark_safe(value)  # S308

# cdef class with method
cdef class MyClass:
    def method(self):
        value = "x"
        mark_safe(value)  # S308

# Negative
def ok_fn():
    mark_safe("safe")
