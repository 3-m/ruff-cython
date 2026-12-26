import os

# Python baseline - should report
def python_exists():
    exists = os.path.exists("/foo")  # PTH110

# cdef function
cdef cdef_exists():
    exists = os.path.exists("/tmp")  # PTH110

# cpdef function
cpdef cpdef_exists():
    exists = os.path.exists("/tmp/x")  # PTH110

# cdef class
cdef class ExistsClass:
    def py_method(self):
        exists = os.path.exists("/x")  # PTH110

    cdef cdef_method(self):
        exists = os.path.exists("/y")  # PTH110

    cpdef cpdef_method(self):
        exists = os.path.exists("/z")  # PTH110

# Negative case - should not report
def no_report():
    x = "exists"
