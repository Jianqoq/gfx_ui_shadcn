"""Exact cardinal-rule evaluation from raw CLDR, independent of native bounded operands."""
import re
from decimal import Decimal,localcontext
def category(text,rules,exponent=0):
    if text is None:return "other"
    integer,_,fraction=text.partition(".")
    values={"n":Decimal(text),"i":int(integer),"v":len(fraction),"w":len(fraction.rstrip("0")),
            "f":int(fraction or "0"),"t":int(fraction.rstrip("0") or "0"),"e":exponent,"c":exponent}
    def relation(condition):
        operand,mod,operator,ranges=re.fullmatch(r"([nivwftce])(?: % ([0-9]+))? (=|!=) (.*)",condition).groups()
        value=values[operand]
        if mod:
            with localcontext() as context:context.prec=1000;value%=int(mod)
        matches=False
        for item in ranges.split(","):
            ends=item.strip().split("..");low=int(ends[0]);high=int(ends[-1])
            matches|=low<=value<=high and value==int(value)
        return not matches if operator=="!=" else matches
    return next((name for name,condition in rules if name!="other" and
                 any(all(relation(term.strip()) for term in alt.split(" and ")) for alt in condition.split(" or "))),"other")
