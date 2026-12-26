# Python case - inside a function
def python_baseline():
    if False:
        condition_is_not_evaluated()  # v RUF047
    else:
        pass

# cdef function - with if/else inside
cdef void cdef_check():
    if False:
        x()  # v RUF047
    else:
        pass

# cpdef function - with if/else inside
cpdef void cpdef_check():
    if False:
        y()  # v RUF047
    else:
        pass

# cdef class with method containing else
cdef class ElseClass:
    def check(self):
        if False:
            z()  # v RUF047
        else:
            pass

# OK - else with actual statement
def good_func():
    if True:
        pass
    else:
        print("not removed")

