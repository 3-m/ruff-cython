import os

# Python baseline - should report
def python_isfile():
    is_file = os.path.isfile("/foo")  # PTH113

# cdef function
cdef cdef_isfile():
    is_file = os.path.isfile("/tmp")  # PTH113

# cpdef function
cpdef cpdef_isfile():
    is_file = os.path.isfile("/tmp/x")  # PTH113

# cdef class
cdef class IsfileClass:
    def py_method(self):
        is_file = os.path.isfile("/x")  # PTH113

    cdef cdef_method(self):
        is_file = os.path.isfile("/y")  # PTH113

    cpdef cpdef_method(self):
        is_file = os.path.isfile("/z")  # PTH113

# Negative case - should not report
def no_report():
    x = "isfile"
