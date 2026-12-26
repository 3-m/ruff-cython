# RET508: superfluous-else-break

# Python baseline
def test_ret508_python(x, y, z):
    for i in x:
        if i > y:
            break
        else:  # RET508
            a = z

# cdef function with loop
cdef void test_ret508_cdef():
    cdef int i
    for i in range(10):
        if i > 5:
            break
        else:  # RET508
            print(i)

# cpdef function with loop
cpdef void test_ret508_cpdef():
    cdef int i
    for i in range(10):
        if i > 5:
            break
        else:  # RET508
            print(i)

# cdef class method
cdef class BreakHelper:
    def loop(self):
        for i in range(10):
            if i > 5:
                break
            else:  # RET508
                print(i)
