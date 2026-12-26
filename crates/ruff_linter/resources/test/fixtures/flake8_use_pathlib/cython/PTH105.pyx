import os

# Python baseline - should report
def python_replace():
    os.replace("/foo", "/bar")  # PTH105

# cdef function
cdef cdef_replace():
    os.replace("/src", "/dst")  # PTH105

# cpdef function
cpdef cpdef_replace():
    os.replace("/a", "/b")  # PTH105

# cdef class
cdef class ReplaceClass:
    def py_method(self):
        os.replace("/x", "/y")  # PTH105

    cdef cdef_method(self):
        os.replace("/p", "/q")  # PTH105

    cpdef cpdef_method(self):
        os.replace("/u", "/v")  # PTH105

# Negative case - should not report
def no_report():
    path = "/foo"
    x = "replace"
