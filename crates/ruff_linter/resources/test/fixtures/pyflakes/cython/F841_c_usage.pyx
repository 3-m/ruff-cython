cdef struct Item:
    int value

cdef extern from *:
    """
    static void consume_int(int *value) {}
    """
    void consume_int(int*) noexcept nogil

cdef int address_passed() noexcept nogil:
    cdef int value
    consume_int(&value)
    return value

cdef int address_assigned() noexcept nogil:
    cdef int value
    cdef int* pointer = &value
    return pointer[0]

cdef int member_access() noexcept nogil:
    cdef Item item
    cdef Item* pointer = &item
    pointer.value = 1
    return item.value

cdef int member_address() noexcept nogil:
    cdef Item item
    consume_int(&item.value)
    return 1

cdef int array_access() noexcept nogil:
    cdef int values[1]
    values[0] = 1
    return values[0]

cdef int sized() noexcept nogil:
    cdef int value
    return sizeof(value)

cdef int cast_value() noexcept nogil:
    cdef int value
    return <int>value

cdef int multi_declarator_address() noexcept nogil:
    cdef int first, second
    consume_int(&second)
    return first

cdef int unused() noexcept nogil:
    cdef int unused  # F841
    return 1

def unused_python():
    assigned = 1  # F841
    return None

cpdef int cpdef_c_usage():
    cdef int value
    consume_int(&value)
    unused = 1  # F841
    return value

cdef class CUsage:
    cdef int method(self):
        cdef int value
        consume_int(&value)
        unused = 1  # F841
        return value
