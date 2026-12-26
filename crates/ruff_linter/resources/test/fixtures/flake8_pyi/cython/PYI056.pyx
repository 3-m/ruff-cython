# PYI056: unsupported-method-call-on-all
__all__ = ["a"]

# Python baseline - reported
def py_func():
    __all__.append("b")  # PYI056

# Cdef function - reported
cdef void cdef_func():
    __all__.extend(["c"])  # PYI056

# Cpdef function - reported
cpdef void cpdef_func():
    __all__.remove("a")  # PYI056

# Cdef class - reported
cdef class Holder:
    def method(self):
        __all__.append("d")  # PYI056

    cdef void c_method(self):
        __all__.extend(["e"])  # PYI056

# Module-level - reported
__all__.append("f")  # PYI056

# Negative cases
__all__ += ["g"]
names = ["h"]
names.append("i")
