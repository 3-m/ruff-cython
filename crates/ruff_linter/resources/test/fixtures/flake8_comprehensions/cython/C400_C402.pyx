# C400: unnecessary generator list
# C401: unnecessary generator set
# C402: unnecessary generator dict
# not-applicable(cpdef): cython error "closures inside cpdef functions not yet supported"

# Python baseline case - should report all three
list(x for x in range(3))  # C400
set(x for x in range(3))  # C401
dict((x, x) for x in range(3))  # C402

def counted_generators(n):
    list(i for i from 0 <= i < n)  # no diagnostic
    set(i for i from 0 <= i < n)  # no diagnostic

# Negative case - should not report
result = [x for x in range(3)]  # list comprehension, not list()
result = {x for x in range(3)}  # set comprehension, not set()
result = {x: x for x in range(3)}  # dict comprehension, not dict()

# cdef function context
cdef void test_cdef():
    result1 = list(x for x in [1, 2, 3])  # C400
    result2 = set(x for x in [1, 2, 3])  # C401
    result3 = dict((x, x) for x in [1, 2, 3])  # C402

# cdef class context
cdef class GeneratorTestClass:
    cdef list values

    def __init__(self):
        self.values = [1, 2, 3]

    def make_list(self):
        return list(x for x in self.values)  # C400

    def make_set(self):
        return set(x for x in self.values)  # C401

    def make_dict(self):
        return dict((x, x) for x in self.values)  # C402
