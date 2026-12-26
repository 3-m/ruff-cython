# FURB142: for-loop-set-mutations

def set_mutations():
    # Python case
    s = set()
    for x in [1, 2, 3]:  # FURB142
        s.add(x)

def set_discard():
    s = set()
    for x in (1, 2, 3):  # FURB142
        s.discard(x)

# Cython cdef case
cdef set_mutations_cdef():
    s = set()
    for x in [1, 2, 3]:  # FURB142
        s.add(x)
    return s

# Cython cpdef case
cpdef set_mutations_cython():
    # Cython case
    s = set()
    for x in [1, 2, 3]:  # FURB142
        s.add(x)
    return s

# Cython cdef class case
cdef class SetAccumulator:
    def accumulate(self):
        s = set()
        for x in [1, 2, 3]:  # FURB142
            s.add(x)
        return s
