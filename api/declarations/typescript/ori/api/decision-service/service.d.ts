import { In as taskanswer_In } from './taskanswer/in';
import { Out as taskanswer_Out } from './taskanswer/out';
import { In as taskdecisions_In } from './taskdecisions/in';
import { Out as taskdecisions_Out } from './taskdecisions/out';
export interface DecisionService {
    taskDecisions(arg: taskdecisions_In): Promise<taskdecisions_Out>;
    taskAnswer(arg: taskanswer_In): Promise<taskanswer_Out>;
}
