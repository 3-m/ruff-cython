cdef class Node:
    cdef int depth(self):
        if self.next is None:
            return 1
        return 1 + self.next.depth()


cdef Node head = Node()
