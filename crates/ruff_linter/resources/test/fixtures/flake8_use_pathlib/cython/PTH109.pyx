import os

# Python baseline - should report
def python_getcwd():
    cwd = os.getcwd()  # PTH109

# cdef function
cdef cdef_getcwd():
    cwd = os.getcwd()  # PTH109

# cpdef function
cpdef cpdef_getcwd():
    cwd = os.getcwd()  # PTH109

# cdef class
cdef class GetcwdClass:
    def py_method(self):
        cwd = os.getcwd()  # PTH109

    cdef cdef_method(self):
        cwd = os.getcwd()  # PTH109

    cpdef cpdef_method(self):
        cwd = os.getcwd()  # PTH109

# Negative case - should not report
def no_report():
    x = "getcwd"
