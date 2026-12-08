import assert from 'node:assert/strict';
const base='./calendar-deps/node_modules/react-day-picker/dist/esm/';
const {DateLib}=await import(base+'classes/DateLib.js');
const {getMonthOptions}=await import(base+'helpers/getMonthOptions.js');
const {getYearOptions}=await import(base+'helpers/getYearOptions.js');
const civil=new DateLib();
const d=(y,m,day)=>new Date(y,m-1,day);
const period=(date)=>Math.min(12,Math.floor(civil.differenceInCalendarDays(date,d(date.getFullYear(),1,1))/28));
const start=(year,index)=>civil.addDays(d(year,1,1),index*28);
const reporting=new DateLib({}, {
  getMonth:period,
  startOfMonth:(date)=>start(date.getFullYear(),period(date)),
  endOfMonth:(date)=>period(date)===12?dateEnd(date):civil.addDays(start(date.getFullYear(),period(date)+1),-1),
  eachMonthOfInterval:({start:first})=>Array.from({length:13},(_,i)=>start(first.getFullYear(),i)),
  setMonth:(date,month)=>start(date.getFullYear(),month),
  setYear:(date,year)=>start(year,period(date)),
});
function dateEnd(date){return d(date.getFullYear(),12,31)}
const formatter={
  formatMonthDropdown(date){return 'P'+String(period(date)+1).padStart(2,'0')+' '+date.getFullYear()},
  formatYearDropdown(date){return String(date.getFullYear())}
};
const first=d(2025,1,1), end=d(2026,12,31), today=d(2025,10,15);
const oldMonths=getMonthOptions(today,first,end,formatter,reporting);
assert.equal(oldMonths.length,13);
assert.deepEqual(oldMonths.at(-1),{value:12,label:'P13 2025',disabled:false});
assert.deepEqual(getYearOptions(first,end,formatter,reporting).map(x=>x.value),[2025,2026]);
const december=reporting.setMonth(reporting.startOfMonth(today),12);
assert.equal(+december,+d(2025,12,3));
const following=reporting.setYear(december,2026);
assert.equal(+following,+d(2026,12,3));
const newMonths=getMonthOptions(following,first,end,formatter,reporting);
assert.deepEqual(newMonths.at(-1),{value:12,label:'P13 2026',disabled:false});
console.log('Pinned DayPicker supports all thirteen reporting periods and refreshes their year-dependent labels');
