cdef class Node:
    cdef public int value
    cdef Node next

    cdef int depth(self)
