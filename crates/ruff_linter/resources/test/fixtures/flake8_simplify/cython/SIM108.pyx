# SIM108: if-else-block-instead-of-if-exp
a = True
if a:  # SIM108
    b = 1
else:
    b = 2

# Cython context with C types
cdef int test_sim108():
    cdef bint flag = True
    cdef int result
    if flag:  # SIM108
        result = 1
    else:
        result = 2
    return result

# Cython context with cpdef
cpdef int sim108_cpdef(bint condition):
    cdef int value
    if condition:  # SIM108
        value = 10
    else:
        value = 20
    return value

# Cython cdef class context
cdef class TestClass:
    def method(self, condition):
        if condition:  # SIM108
            value = 10
        else:
            value = 20
        return value
