# UP048: while-one
# Fires on while 1: instead of while True:

# Python baseline case
while 1:  # UP048
    break

# Cython context: cdef function
cdef loop_cdef():
    while 1:  # UP048
        break

# Cython context: cpdef function
cpdef loop_cpdef():
    while 1:  # UP048
        break

# Cython context: cdef class with methods
cdef class LoopHandler:
    # cdef method
    cdef loop_cdef_method(self):
        while 1:  # UP048
            break
    
    # cpdef method
    cpdef loop_cpdef_method(self):
        while 1:  # UP048
            break
    
    # regular def method
    def loop_def_method(self):
        while 1:  # UP048
            break

# Negative case: already using True
while True:
    break
