# F501: percent-format-invalid-format - Python def baseline
_ = "%(a)" % {"a": 1}  # F501
_ = "%(a)s" % {"a": 1}

# cdef function - should report
cdef void cdef_format_invalid():
    _ = "%(a)" % {"a": 1}  # F501

# cpdef function - should report
cpdef object cpdef_format_invalid():
    _ = "%(a)" % {"a": 1}  # F501
    return _

# cdef class - should report
cdef class MyClass:
    def method_format_invalid(self):
        _ = "%(a)" % {"a": 1}  # F501
    
    cpdef method_format_invalid_cpdef(self):
        _ = "%(a)" % {"a": 1}  # F501

# Negative case - valid format
def valid_format():
    _ = "%(a)s" % {"a": 1}
    return _
