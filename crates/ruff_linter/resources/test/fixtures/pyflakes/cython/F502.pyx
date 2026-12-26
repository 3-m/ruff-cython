# F502: percent-format-expected-mapping - Python def baseline
_ = "%(a)s" % (1,)  # F502
_ = "%(a)s" % {"a": 1}

# cdef function - should report
cdef void cdef_format_mapping():
    _ = "%(a)s" % (1,)  # F502

# cpdef function - should report
cpdef object cpdef_format_mapping():
    _ = "%(a)s" % (1,)  # F502
    return _

# cdef class - should report
cdef class MyClass:
    def method_format_mapping(self):
        _ = "%(a)s" % (1,)  # F502
    
    cpdef method_format_mapping_cpdef(self):
        _ = "%(a)s" % (1,)  # F502

# Negative case - valid mapping
def valid_mapping():
    _ = "%(a)s" % {"a": 1}
    return _
