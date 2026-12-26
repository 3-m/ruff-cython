# F503: percent-format-expected-sequence - Python def baseline
_ = "%s %s" % {"a": 1}  # F503
_ = "%s %s" % (1, 2)

# cdef function - should report
cdef void cdef_format_sequence():
    _ = "%s %s" % {"a": 1}  # F503

# cpdef function - should report
cpdef object cpdef_format_sequence():
    _ = "%s %s" % {"a": 1}  # F503
    return _

# cdef class - should report
cdef class MyClass:
    def method_format_sequence(self):
        _ = "%s %s" % {"a": 1}  # F503
    
    cpdef method_format_sequence_cpdef(self):
        _ = "%s %s" % {"a": 1}  # F503

# Negative case - valid sequence
def valid_sequence():
    _ = "%s %s" % (1, 2)
    return _
