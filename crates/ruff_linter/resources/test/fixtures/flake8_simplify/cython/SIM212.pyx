# SIM212: if-expr-with-twisted-arms
# This rule applies when: condition is `not x` and else branch is `x`
a = True
b = 42

# Python context
c = b if not a else a  # SIM212

# cdef function
cdef void cdef_func():
    cdef int x = 1
    cdef int y = 2
    cdef int result = y if not x else x  # SIM212

# cpdef function
cpdef void cpdef_func():
    x = 1
    y = 2
    result = y if not x else x  # SIM212

# cdef class with methods
cdef class TwistedArmsChecker:
    def def_method(self):
        x = True
        y = 5
        z = y if not x else x  # SIM212
    
    cdef void cdef_method(self):
        cdef int x = 1
        cdef int y = 2
        cdef int result = y if not x else x  # SIM212
    
    cpdef void cpdef_method(self):
        x = 1
        y = 2
        result = y if not x else x  # SIM212
