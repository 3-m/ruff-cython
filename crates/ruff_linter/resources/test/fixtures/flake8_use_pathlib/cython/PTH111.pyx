import os

# Python baseline - should report
def python_expanduser():
    expanded = os.path.expanduser("~/foo")  # PTH111

# cdef function
cdef cdef_expanduser():
    expanded = os.path.expanduser("~/x")  # PTH111

# cpdef function
cpdef cpdef_expanduser():
    expanded = os.path.expanduser("~/y")  # PTH111

# cdef class
cdef class ExpanduserClass:
    def py_method(self):
        expanded = os.path.expanduser("~/a")  # PTH111

    cdef cdef_method(self):
        expanded = os.path.expanduser("~/b")  # PTH111

    cpdef cpdef_method(self):
        expanded = os.path.expanduser("~/c")  # PTH111

# Negative case - should not report
def no_report():
    x = "expanduser"
