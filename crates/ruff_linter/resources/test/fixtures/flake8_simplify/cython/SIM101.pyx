# SIM101: duplicate-isinstance-call
# Test in Python context
a = 5
if isinstance(a, int) or isinstance(a, float):  # SIM101
    pass

# Test in cdef function context
cdef void test_cdef():
    cdef object obj = 5
    if isinstance(obj, int) or isinstance(obj, float):  # SIM101
        pass

# Test in cpdef function context
cpdef void test_cpdef():
    cdef object obj = 5
    if isinstance(obj, int) or isinstance(obj, float):  # SIM101
        pass

# Test in cdef class
cdef class TestClass:
    def method(self, obj):
        if isinstance(obj, int) or isinstance(obj, float):  # SIM101
            pass

# Test with C-typed values in isinstance
cdef void test_c_types():
    cdef object py_obj = 5
    # Python isinstance on Python values
    if isinstance(py_obj, int) or isinstance(py_obj, str):  # SIM101
        pass

# Negative case - should not trigger
cdef void negative():
    cdef object x = 1
    cdef object y = 2
    if isinstance(x, int) or y:
        pass
