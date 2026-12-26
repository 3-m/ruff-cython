# SIM300: yoda-conditions
x = 5
if "constant" == x:  # SIM300
    pass

if 10 == x:  # SIM300
    pass

# cdef function
cdef void cdef_func():
    cdef int value = 42
    if 42 == value:  # SIM300
        pass

# cpdef function
cpdef void cpdef_func(int n):
    if 0 == n:  # SIM300
        pass

# cdef class with methods
cdef class YodaChecker:
    def def_method(self):
        x = 5
        if "constant" == x:  # SIM300
            pass
    
    cdef void cdef_method(self):
        cdef int value = 42
        if 42 == value:  # SIM300
            pass
    
    cpdef void cpdef_method(self):
        x = 5
        if "constant" == x:  # SIM300
            pass

# OK: not a literal on left
def ok_comparison(x):
    if x == 5:
        pass
