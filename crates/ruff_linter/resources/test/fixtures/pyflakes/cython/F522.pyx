# F522: string-dot-format-extra-named-arguments

# Python baseline
_ = "{a}".format(a=1, b=2)  # F522

# cdef function
cdef cdef_f522():
    _ = "{a}".format(a=1, b=2)  # F522

# cpdef function
cpdef cpdef_f522():
    _ = "{a}".format(a=1, b=2)  # F522

# cdef class
cdef class F522Class:
    def py_method(self):
        _ = "{a}".format(a=1, b=2)  # F522

    cdef cdef_method(self):
        _ = "{a}".format(a=1, b=2)  # F522

    cpdef cpdef_method(self):
        _ = "{a}".format(a=1, b=2)  # F522

# Negative case - should not report
_ = "{a}".format(a=1)
