import warnings

def func():
    # Should trigger - missing stacklevel
    warnings.warn("message")  # B028

def func2():
    # Ok
    warnings.warn("message", stacklevel=2)

cdef void cdef_func():
    warnings.warn("message")  # B028

cpdef void cpdef_func():
    warnings.warn("message")  # B028

cdef class WarningClass:
    def warn_method(self):
        warnings.warn("message")  # B028
