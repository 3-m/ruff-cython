# PLR0911: too-many-return-statements
# Multiple return statements
def many_returns(x):  # PLR0911
    if x == 1:
        return 1
    elif x == 2:
        return 2
    elif x == 3:
        return 3
    elif x == 4:
        return 4
    elif x == 5:
        return 5
    elif x == 6:
        return 6
    elif x == 7:
        return 7
    elif x == 8:
        return 8
    return 9

# Cython cdef version
cdef int many_returns_cdef(int x):  # PLR0911
    if x == 1:
        return 1
    elif x == 2:
        return 2
    elif x == 3:
        return 3
    elif x == 4:
        return 4
    elif x == 5:
        return 5
    elif x == 6:
        return 6
    elif x == 7:
        return 7
    elif x == 8:
        return 8
    return 9

# Cython cpdef version
cpdef int many_returns_cpdef(int x):  # PLR0911
    if x == 1:
        return 1
    elif x == 2:
        return 2
    elif x == 3:
        return 3
    elif x == 4:
        return 4
    elif x == 5:
        return 5
    elif x == 6:
        return 6
    elif x == 7:
        return 7
    elif x == 8:
        return 8
    return 9

# Cython: cdef class
cdef class ReturnCounter:
    cpdef int count_returns(self, int x):  # PLR0911
        if x == 1:
            return 1
        elif x == 2:
            return 2
        elif x == 3:
            return 3
        elif x == 4:
            return 4
        elif x == 5:
            return 5
        elif x == 6:
            return 6
        elif x == 7:
            return 7
        elif x == 8:
            return 8
        return 9
