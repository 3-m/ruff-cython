# Python case: except with empty tuple
try:
    pass
except ():  # B029
    pass

# Cython case: cpdef function with except empty tuple
cpdef void cython_except_empty():
    try:
        pass
    except ():  # B029
        pass

# Cython case: cdef function with except empty tuple
cdef void cdef_except_empty():
    try:
        pass
    except ():  # B029
        pass

# Cython cdef class case
cdef class ExceptChecker:
    def check_empty_except(self):
        try:
            pass
        except ():  # B029
            pass

# OK case: except with exception
try:
    pass
except ValueError:
    pass
