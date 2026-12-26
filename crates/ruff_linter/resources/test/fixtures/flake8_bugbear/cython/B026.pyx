# Python case: *args after keyword argument
def foo(bar, baz, bam):
    print(bar, baz, bam)

bar_baz = ["bar", "baz"]

foo(baz="baz", bam="bam", *["bar"])  # B026

# Cython cdef function - call function with *args after keyword
cdef void test_call():
    foo(baz="baz", bam="bam", *["bar"])  # B026

# Cython cpdef function - call with *args after keyword
cpdef void cpdef_test_call():
    foo(baz="baz", bam="bam", *["bar"])  # B026

# Cython cdef class - call from def method (works)
cdef class ArgUnpacker:
    def unpack_args(self):
        # Can call python function from def method
        foo(baz="baz", bam="bam", *["bar"])  # B026

# Negative case inside def (Python in cdef class)
cdef class PythonCalls:
    def ok_case(self):
        foo(*["bar"], baz="baz", bam="bam")  # OK
