def f():
    # ruff: disable[E741, F841]
    # ^ RUF104
    I = 1


cdef int g():
    # ruff: disable[E741, F841]
    # ^ RUF104
    I = 1
    return 0


cpdef int h():
    # ruff: disable[E741, F841]
    # ^ RUF104
    J = 2
    return 1


cdef class MyClass:
    def method(self):
        # ruff: disable[E741, F841]
        # ^ RUF104
        K = 3
