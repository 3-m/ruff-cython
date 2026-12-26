import os

# Python baseline - should report
def python_remove():
    os.remove("/foo")  # PTH107

# cdef function
cdef cdef_remove():
    os.remove("/tmp")  # PTH107

# cpdef function
cpdef cpdef_remove():
    os.remove("/tmp/x")  # PTH107

# cdef class
cdef class RemoveClass:
    def py_method(self):
        os.remove("/x")  # PTH107

    cdef cdef_method(self):
        os.remove("/y")  # PTH107

    cpdef cpdef_method(self):
        os.remove("/z")  # PTH107

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "remove"
