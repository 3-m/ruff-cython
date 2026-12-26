cdef int cdef_function():
    index = 0
    for value in range(3):
        print(index, value)
        index += 1  # SIM113
    return 0


cpdef int cpdef_function():
    index = 0
    for value in range(3):
        print(index, value)
        index += 1  # SIM113
    return 0


cdef class TestClass:
    def method(self):
        index = 0
        for value in range(3):
            print(index, value)
            index += 1  # SIM113
        return 0
