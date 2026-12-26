# PLW0711: binary-op-exception

# Python baseline - should fire: binary-op in except clause
try:
    pass
except ValueError or TypeError:  # PLW0711
    pass

# Should fire: and operation
try:
    pass
except IOError and RuntimeError:  # PLW0711
    pass

# Valid: tuple of exceptions is OK
try:
    pass
except (ValueError, TypeError):
    pass

# Cython case: cdef function
cdef void cython_except_cdef():
    try:
        pass
    except ValueError or RuntimeError:  # PLW0711
        pass

# Cython case: cpdef function
cpdef void cython_except_cpdef():
    try:
        pass
    except IOError and RuntimeError:  # PLW0711
        pass

# Cython case: cdef class method
cdef class ExceptionHandler:
    def handle_cdef_method(self):
        try:
            pass
        except ValueError or TypeError:  # PLW0711
            pass
    
    cpdef void handle_cpdef_method(self):
        try:
            pass
        except IOError and RuntimeError:  # PLW0711
            pass
