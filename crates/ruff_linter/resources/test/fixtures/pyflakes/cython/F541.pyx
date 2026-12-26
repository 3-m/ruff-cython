# F541: f-string-missing-placeholders

x = 1

# Python baseline
_ = f"hello"  # F541

# cdef function
cdef cdef_f541():
    _ = f"hello"  # F541

# cpdef function
cpdef cpdef_f541():
    _ = f"hello"  # F541

# cdef class
cdef class F541Class:
    def py_method(self):
        _ = f"hello"  # F541

    cdef cdef_method(self):
        _ = f"hello"  # F541

    cpdef cpdef_method(self):
        _ = f"hello"  # F541

# Negative case - should not report
_ = f"hello {x}"
