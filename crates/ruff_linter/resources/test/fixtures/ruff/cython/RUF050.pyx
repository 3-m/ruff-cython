# Python case - inside a function  
def python_baseline():
    # v RUF050
    if True:
        pass

# cdef function - if with side-effect-free condition
cdef void cdef_check():
    # v RUF050
    if True:
        pass

# cpdef function - if with simple comparison
cpdef void cpdef_check():
    # v RUF050
    if True:
        ...

# cdef class with method containing if
cdef class IfClass:
    def check(self):
        # v RUF050
        if True:
            pass

# OK - if with actual statement
def good_func():
    if True:
        print("not removed")

