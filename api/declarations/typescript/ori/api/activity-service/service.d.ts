import { In as recap_In } from './recap/in';
import { Out as recap_Out } from './recap/out';
import { In as timeline_In } from './timeline/in';
import { Out as timeline_Out } from './timeline/out';
export interface ActivityService {
    recap(arg: recap_In): Promise<recap_Out>;
    timeline(arg: timeline_In): Promise<timeline_Out>;
}
