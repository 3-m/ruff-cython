# Test: PLW0717 - too-many-statements-in-try-clause
# Cython try clause with many statements

try:  # PLW0717
    a = 1
    b = 2
    c = 3
    d = 4
    e = 5
    f = 6
except Exception:
    pass

# Cython: cdef function with try clause
cdef void c_try_many():
    try:  # PLW0717
        a = 1
        b = 2
        c = 3
        d = 4
        e = 5
        f = 6
    except Exception:
        pass

# Cython: cpdef function with try clause
cpdef void c_try_many_cpdef():
    try:  # PLW0717
        a = 1
        b = 2
        c = 3
        d = 4
        e = 5
        f = 6
    except Exception:
        pass

# Cython: cdef class method with try clause
cdef class TryHandler:
    def handle_def(self):
        try:  # PLW0717
            a = 1
            b = 2
            c = 3
            d = 4
            e = 5
            f = 6
        except Exception:
            pass
    
    cpdef void handle_cpdef(self):
        try:  # PLW0717
            a = 1
            b = 2
            c = 3
            d = 4
            e = 5
            f = 6
        except Exception:
            pass

# Expected OK: fewer statements
try:
    a = 1
    b = 2
except Exception:
    pass
