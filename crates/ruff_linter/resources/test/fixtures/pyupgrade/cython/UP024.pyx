# UP024: os_error_alias
# IOError, WindowsError, etc. should be replaced with OSError

# Python baseline: should fire on except IOError
try:
    pass
except IOError:  # UP024
    pass

# Python baseline: should NOT fire on except OSError
try:
    pass
except OSError:
    pass

# cdef function: should fire
cdef void check_cdef():
    try:
        pass
    except IOError:  # UP024
        pass

# cpdef function: should fire
cpdef void check_cpdef():
    try:
        pass
    except WindowsError:  # UP024
        pass

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        try:
            pass
        except IOError:  # UP024
            pass
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        try:
            pass
        except WindowsError:  # UP024
            pass
    
    # def method: should fire
    def method_def(self):
        try:
            pass
        except IOError:  # UP024
            pass

# Negative case: OSError is correct
def negative_case():
    try:
        pass
    except OSError:
        pass
