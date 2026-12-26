# UP034: extraneous-parentheses
# print(("foo")) has unnecessary parentheses

# Python baseline: should fire
print(("foo"))  # UP034

# Python baseline: should NOT fire
print("foo")

# cdef function: should fire
cdef void check_cdef():
    print(("bar"))  # UP034

# cpdef function: should fire
cpdef void check_cpdef():
    print(("baz"))  # UP034

# cdef class with methods
cdef class MyClass:
    # cdef method: should fire
    cdef void method_cdef(self):
        print(("qux"))  # UP034
    
    # cpdef method: should fire
    cpdef void method_cpdef(self):
        print(("quux"))  # UP034
    
    # def method: should fire
    def method_def(self):
        print(("corge"))  # UP034

# Negative case: no extra parens
def negative_case():
    print("grault")
