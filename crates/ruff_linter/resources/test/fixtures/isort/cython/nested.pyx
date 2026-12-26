cimport zeta  # I001
cimport alpha


def f():
    import yankee  # I001
    import bravo
    return bravo


cdef int g():
    import xray  # I001
    import charlie
    return charlie


cpdef int h():
    import whiskey  # I001
    import delta
    return 0


cdef class Holder:
    def method(self):
        import victor  # I001
        import echo
        return echo

    cpdef int c_method(self):
        import uniform  # I001
        import foxtrot
        return 0
