# PYI006: bad-version-info-comparison
import sys

# Python baseline - reported
def py_func():
    if sys.version_info > (3, 10):  # PYI006
        pass
    if sys.version_info >= (3, 10):  # no diagnostic
        pass
    if sys.version_info < (3, 10):  # no diagnostic
        pass

# Cdef function - reported
cdef void cdef_func():
    if sys.version_info == (3, 10):  # PYI006
        pass
    if sys.version_info >= (3, 10):  # no diagnostic
        pass

# Cpdef function - reported
cpdef void cpdef_func():
    if sys.version_info <= (3, 10):  # PYI006
        pass
    elif sys.version_info > (3, 11):  # PYI006
        pass

# Cdef class - reported in the class body and in a method
cdef class Holder:
    if sys.version_info > (3, 10):  # PYI006
        pass

    def method(self):
        if sys.version_info > (3, 10):  # PYI006
            pass

    cdef void c_method(self):
        if sys.version_info <= (3, 10):  # PYI006
            pass

# Module-level - reported
if sys.version_info == (3, 10):  # PYI006
    pass
