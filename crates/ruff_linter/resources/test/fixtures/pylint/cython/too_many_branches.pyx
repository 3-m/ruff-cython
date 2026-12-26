# PLR0912: Too many branches (default limit is 12)

# Python baseline with many branches
def many_branches(x):  # PLR0912
    if x == 1:
        pass
    elif x == 2:
        pass
    elif x == 3:
        pass
    elif x == 4:
        pass
    elif x == 5:
        pass
    elif x == 6:
        pass
    elif x == 7:
        pass
    elif x == 8:
        pass
    elif x == 9:
        pass
    elif x == 10:
        pass
    elif x == 11:
        pass
    elif x == 12:
        pass
    elif x == 13:
        pass

# Negative case - few branches
def few_branches(x):
    if x > 0:
        pass
    else:
        pass

# cdef function with many branches
cdef void cdef_many_branches(int x):  # PLR0912
    if x == 1:
        pass
    elif x == 2:
        pass
    elif x == 3:
        pass
    elif x == 4:
        pass
    elif x == 5:
        pass
    elif x == 6:
        pass
    elif x == 7:
        pass
    elif x == 8:
        pass
    elif x == 9:
        pass
    elif x == 10:
        pass
    elif x == 11:
        pass
    elif x == 12:
        pass
    elif x == 13:
        pass

# cpdef function with many branches
cpdef void cpdef_many_branches(int x):  # PLR0912
    if x == 1:
        pass
    elif x == 2:
        pass
    elif x == 3:
        pass
    elif x == 4:
        pass
    elif x == 5:
        pass
    elif x == 6:
        pass
    elif x == 7:
        pass
    elif x == 8:
        pass
    elif x == 9:
        pass
    elif x == 10:
        pass
    elif x == 11:
        pass
    elif x == 12:
        pass
    elif x == 13:
        pass

# cdef class with methods
cdef class CythonClass:
    def python_method(self, x):  # PLR0912
        if x == 1:
            pass
        elif x == 2:
            pass
        elif x == 3:
            pass
        elif x == 4:
            pass
        elif x == 5:
            pass
        elif x == 6:
            pass
        elif x == 7:
            pass
        elif x == 8:
            pass
        elif x == 9:
            pass
        elif x == 10:
            pass
        elif x == 11:
            pass
        elif x == 12:
            pass
        elif x == 13:
            pass
    
    cdef void cdef_method(self, int x):  # PLR0912
        if x == 1:
            pass
        elif x == 2:
            pass
        elif x == 3:
            pass
        elif x == 4:
            pass
        elif x == 5:
            pass
        elif x == 6:
            pass
        elif x == 7:
            pass
        elif x == 8:
            pass
        elif x == 9:
            pass
        elif x == 10:
            pass
        elif x == 11:
            pass
        elif x == 12:
            pass
        elif x == 13:
            pass

    cpdef void cpdef_method(self, int x):  # PLR0912
        if x == 1:
            pass
        elif x == 2:
            pass
        elif x == 3:
            pass
        elif x == 4:
            pass
        elif x == 5:
            pass
        elif x == 6:
            pass
        elif x == 7:
            pass
        elif x == 8:
            pass
        elif x == 9:
            pass
        elif x == 10:
            pass
        elif x == 11:
            pass
        elif x == 12:
            pass
        elif x == 13:
            pass

# `for ... from` loops, which only Cython supports, count as branches
cdef void cdef_for_from_branches(int n):  # PLR0912
    cdef int i
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass
    for i from 0 <= i < n:
        pass

# Compile-time branches are counted structurally, without evaluating conditions.
def compile_time_many_branches(x):  # PLR0912
    IF HAVE_FIRST:
        if x:
            pass
    ELIF HAVE_SECOND:
        pass
    ELIF HAVE_THIRD:
        pass
    ELIF HAVE_FOURTH:
        pass
    ELIF HAVE_FIFTH:
        pass
    ELIF HAVE_SIXTH:
        pass
    ELIF HAVE_SEVENTH:
        pass
    ELIF HAVE_EIGHTH:
        pass
    ELIF HAVE_NINTH:
        pass
    ELIF HAVE_TENTH:
        pass
    ELIF HAVE_ELEVENTH:
        pass
    ELSE:
        pass

def compile_time_few_branches():
    IF HAVE_FIRST:
        pass
    ELSE:
        pass
