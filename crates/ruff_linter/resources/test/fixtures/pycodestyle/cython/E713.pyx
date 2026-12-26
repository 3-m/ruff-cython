# E713: not-in-test

# Python baseline
x, y = 1, [1]
if not x in y:  # E713
    pass

# Negative case
if x not in y:
    pass

# cdef function
cdef f_cdef():
    cdef int a = 1
    cdef list b = [1]
    if not a in b:  # E713
        pass

# cpdef function
cpdef f_cpdef():
    cdef int a = 1
    cdef list b = [1]
    if not a in b:  # E713
        pass

# cdef class with methods
cdef class C:
    cdef int x
    
    cdef c_method(self):
        if not self.x in [1, 2, 3]:  # E713
            pass
    
    cpdef cp_method(self):
        if not self.x in [1, 2, 3]:  # E713
            pass
    
    def py_method(self):
        if not self.x in [1, 2, 3]:  # E713
            pass
