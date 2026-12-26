# PLW0602: global-variable-not-assigned

# Python case: global declared but not assigned
DEBUG = True

def foo():
    # PLW0602: global is declared but DEBUG is only read
    global DEBUG  # PLW0602
    if DEBUG:
        print("foo() called")

# Cython cdef
cdef void cdef_func():
    global DEBUG  # PLW0602
    if DEBUG:
        pass

# Cython cpdef
cpdef void cpdef_func():
    global DEBUG  # PLW0602
    if DEBUG:
        pass

# Cython cdef class
cdef class DebugChecker:
    def check(self):
        global DEBUG  # PLW0602
        return DEBUG

# Valid case: global is assigned
def valid_assign():
    # Should NOT fire: DEBUG is assigned
    global DEBUG
    DEBUG = False
