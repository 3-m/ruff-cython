# RET506: superfluous-else-raise

# Python baseline
def test_ret506_python(x, y, z):
    if x:
        raise Exception(y)
    else:  # RET506
        raise Exception(z)

# cdef function
cdef void test_ret506_cdef(bint flag, object msg):
    if flag:
        raise Exception("error")
    else:  # RET506
        raise Exception(msg)

# cpdef function
cpdef void test_ret506_cpdef(bint x, object y, object z):
    if x:
        raise Exception(y)
    else:  # RET506
        raise Exception(z)

# cdef class method
cdef class CdefClass:
    def method(self, x, y, z):
        if x:
            raise Exception(y)
        else:  # RET506
            raise Exception(z)
