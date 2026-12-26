# PYI066: bad-version-info-order
# On a non-stub file this rule is only enabled in preview mode.
import sys

# Python baseline - reported
def py_func():
    if sys.version_info < (3, 10):  # PYI066
        pass
    else:
        pass
    if sys.version_info < (3, 10):  # no diagnostic: there is no `else` branch
        pass
    if sys.version_info >= (3, 10):  # no diagnostic: the newer version comes first
        pass
    else:
        pass

# Cdef function - reported
cdef void cdef_func():
    if sys.version_info < (3, 10):  # PYI066
        pass
    else:
        pass

# Cpdef function - reported
cpdef void cpdef_func():
    if sys.version_info < (3, 10):  # PYI066
        pass
    elif sys.version_info < (3, 11):  # PYI066
        pass
    else:
        pass

# Cdef class - reported in the class body and in a method
cdef class Holder:
    if sys.version_info < (3, 10):  # PYI066
        pass
    else:
        pass

    def method(self):
        if sys.version_info < (3, 10):  # PYI066
            pass
        else:
            pass

    cdef void c_method(self):
        if sys.version_info < (3, 10):  # PYI066
            pass
        else:
            pass

# Module-level - reported
if sys.version_info < (3, 10):  # PYI066
    pass
else:
    pass
