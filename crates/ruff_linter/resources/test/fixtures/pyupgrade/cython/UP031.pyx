# UP031: printf-string-formatting
# % formatting should use .format() or f-strings

# Python baseline: should fire
x = 1
y = "%s" % (x,)  # UP031

# Python baseline: should NOT fire
z = "{}".format(x)

# cdef function: should fire
cdef void check_cdef():
    a = 2
    b = "%s" % (a,)  # UP031

# cpdef function: should fire
cpdef void check_cpdef():
    c = 3
    d = "%s %s" % (c, c)  # UP031

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        e = 4
        f = "%s" % (e,)  # UP031
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        g = 5
        h = "%s" % (g,)  # UP031
    
    # def method: should fire
    def method_def(self):
        i = 6
        j = "%s" % (i,)  # UP031

# Negative case: modern formatting
def negative_case():
    return "{}".format(x)
