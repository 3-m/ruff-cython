cimport alpha
cimport zeta  # I001


def f():
    import bravo
    import yankee  # I001
    return bravo


cdef int g():
    import charlie
    import xray  # I001
    return charlie


cpdef int h():
    import delta
    import whiskey  # I001
    return 0


cdef class Holder:
    def method(self):
        import echo
        import victor  # I001
        return echo

    cpdef int c_method(self):
        import foxtrot
        import uniform  # I001
        return 0
