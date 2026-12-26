# PLE2502: bidirectional-unicode

# Python baseline with bidi char in comment
# Contains bidi: ‮ (RLO) ‮
# ^ PLE2502

# Cython cdef function with bidi in comment
cdef void test_cdef():
    # ‮ bidi in cdef ‮
    # ^ PLE2502
    pass

# Cython cpdef function with bidi in comment
cpdef object test_cpdef():
    # ‮ bidi in cpdef ‮
    # ^ PLE2502
    return None

# Cython cdef class with bidi in comment
cdef class TestClass:
    # ‮ bidi in class ‮
    # ^ PLE2502
    
    def method(self):
        # ‮ bidi in def method ‮
        # ^ PLE2502
        pass
    
    cpdef void cpdef_method(self):
        # ‮ bidi in cpdef method ‮
        # ^ PLE2502
        pass

# Negative case - no bidi characters
def no_bidi():
    pass
