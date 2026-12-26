# FURB171: single-item-membership-test

# Python baseline
def membership_check():
    if 1 in (1,):  # FURB171
        return True
    if "a" in [1]:  # FURB171
        return True
    return False

# cdef function
cdef bint check_membership_cdef():
    if 1 in (1,):  # FURB171
        return True
    return False

# cpdef function
cpdef bint check_membership_cpdef():
    if 1 in (1,):  # FURB171
        return True
    return False

# cdef class
cdef class MembershipTest:
    def test(self):
        if 1 in (1,):  # FURB171
            return True
        return False

