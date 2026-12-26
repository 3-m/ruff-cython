# UP032: f-string
# .format() should use f-string

# Python baseline: should fire
x = 1
y = "{}".format(x)  # UP032

# Python baseline: should NOT fire
z = f"{x}"

# cdef function: should fire
cdef void check_cdef():
    a = 2
    b = "{}".format(a)  # UP032

# cpdef function: should fire
cpdef void check_cpdef():
    c = 3
    d = "{} {}".format(c, c)  # UP032

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        e = 4
        f = "{}".format(e)  # UP032
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        g = 5
        h = "{}".format(g)  # UP032
    
    # def method: should fire
    def method_def(self):
        i = 6
        j = "{}".format(i)  # UP032

# Negative case: f-string
def negative_case():
    return f"{x}"
