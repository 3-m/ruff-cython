# Test PLW0131: named-expr-without-context
# The rule fires on a bare walrus expression used as a whole statement (its result is
# discarded), not on a walrus nested inside another expression like `x = (y := 5)`.

# Plain Python: bare walrus expression statement (should fire)
(a := 42)  # PLW0131
if True:
    (b := 1)  # PLW0131

# OK: walrus result is actually used
if (val := 5) > 0:
    print("Success")
x = (y := 1)

# Cython context: cdef function with a bare walrus statement
cdef check_walrus():
    (c := 10)  # PLW0131
    return c

# Cython: cpdef function
cpdef check_walrus_cpdef():
    (e := 20)  # PLW0131
    return e

# Cython: cdef class method
cdef class Example:
    def method(self):
        (d := 1)  # PLW0131
        return d

# Negative: walrus in context
if (f := 5):
    pass
