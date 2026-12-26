import os

# Python baseline - should report
def python_rename():
    os.rename("/foo", "/bar")  # PTH104

# cdef function
cdef cdef_rename():
    os.rename("/src", "/dst")  # PTH104

# cpdef function
cpdef cpdef_rename():
    os.rename("/a", "/b")  # PTH104

# cdef class
cdef class RenameClass:
    def py_method(self):
        os.rename("/x", "/y")  # PTH104

    cdef cdef_method(self):
        os.rename("/p", "/q")  # PTH104

    cpdef cpdef_method(self):
        os.rename("/u", "/v")  # PTH104

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "rename"
