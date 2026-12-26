# E722: bare-except

# Python baseline
try:
    pass
except:  # E722
    pass

# Negative case
try:
    pass
except ValueError:
    pass

# cdef function
cdef f_cdef():  # E722: cdef function
    try:
        pass
    except:  # E722
        pass

# cpdef function
cpdef f_cpdef():  # E722: cpdef function
    try:
        pass
    except:  # E722
        pass

# cdef class with methods
cdef class C:  # E722: cdef class
    cdef c_method(self):
        try:
            pass
        except:  # E722
            pass
    
    cpdef cp_method(self):
        try:
            pass
        except:  # E722
            pass
    
    def py_method(self):
        try:
            pass
        except:  # E722
            pass
