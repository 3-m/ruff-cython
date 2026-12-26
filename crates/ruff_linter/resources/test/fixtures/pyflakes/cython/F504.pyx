# F504: percent-format-extra-named-arguments - Python def baseline
_ = "%(a)s" % {"a": 1, "b": 2}  # F504
_ = "%(a)s" % {"a": 1}

# cdef function - should report
cdef void cdef_format_extra():
    _ = "%(a)s" % {"a": 1, "b": 2}  # F504

# cpdef function - should report
cpdef object cpdef_format_extra():
    _ = "%(a)s" % {"a": 1, "b": 2}  # F504
    return _

# cdef class - should report
cdef class MyClass:
    def method_format_extra(self):
        _ = "%(a)s" % {"a": 1, "b": 2}  # F504
    
    cpdef method_format_extra_cpdef(self):
        _ = "%(a)s" % {"a": 1, "b": 2}  # F504

# Negative case - no extra arguments
def no_extra():
    _ = "%(a)s" % {"a": 1}
    return _
