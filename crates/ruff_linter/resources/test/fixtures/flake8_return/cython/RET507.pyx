# RET507: superfluous-else-continue

# Python baseline
def test_ret507_python(x, y, z):
    for i in x:
        if i < y:
            continue
        else:  # RET507
            a = z

# cdef function with loop
cdef void test_ret507_cdef():
    cdef int i
    for i in range(10):
        if i < 5:
            continue
        else:  # RET507
            print(i)

# cpdef function with loop
cpdef void test_ret507_cpdef():
    cdef int i
    for i in range(10):
        if i < 5:
            continue
        else:  # RET507
            print(i)

# cdef class method
cdef class LoopHelper:
    def loop(self):
        for i in range(10):
            if i < 5:
                continue
            else:  # RET507
                print(i)
