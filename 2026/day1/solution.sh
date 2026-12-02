#!/usr/bin/env bash
sort_order=-nr
if [[ ${1-} == -l ]]; then
    sort_order=-n
fi
numbers=$(sort -n | uniq -c | sort "$sort_order" | head -3 | awk '{ print $2 }')
prod=1
for number in $numbers; do
    prod=$((prod * number))
done
echo "$prod"