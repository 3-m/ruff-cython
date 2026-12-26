# Should collapse if/else if
x = 1
if x == 1:
    pass
else:  # PLR5501
    if x == 2:
        pass

# Cython version
cdef check_collapsible(int x):
    if x == 1:
        pass
    else:  # PLR5501
        if x == 2:
            pass

# Cython cpdef
cpdef check_collapsible_cpdef(int x):
    if x == 1:
        pass
    else:  # PLR5501
        if x == 2:
            pass

# Cython cdef class
cdef class Collapser:
    def check(self, int x):
        if x == 1:
            pass
        else:  # PLR5501
            if x == 2:
                pass

# Inside cdef function
cdef void check_inside_cdef(int y):
    if y == 5:
        pass
    else:  # PLR5501
        if y == 10:
            pass

# Inside cpdef function
cpdef void check_inside_cpdef(int z):
    if z == 7:
        pass
    else:  # PLR5501
        if z == 14:
            pass

# Inside cdef class method
cdef class CollapserClass:
    def collapse_check(self, int val):
        if val == 3:
            pass
        else:  # PLR5501
            if val == 6:
                pass
