# E305: blank-lines-after-function-or-class
def f():
    pass
x = 1  # E305


def g():
    pass


y = 1

# not-applicable(cdef): rule scope "Two blank lines are expected between functions and classes"
# not-applicable(cpdef): rule scope "Two blank lines are expected between functions and classes"
# not-applicable(cdef class): rule scope "Two blank lines are expected between functions and classes"

