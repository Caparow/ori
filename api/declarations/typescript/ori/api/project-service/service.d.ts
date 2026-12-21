import { In as projectadd_In } from './projectadd/in';
import { Out as projectadd_Out } from './projectadd/out';
import { In as projectlist_In } from './projectlist/in';
import { Out as projectlist_Out } from './projectlist/out';
import { In as projectstatus_In } from './projectstatus/in';
import { Out as projectstatus_Out } from './projectstatus/out';
export interface ProjectService {
    projectAdd(arg: projectadd_In): Promise<projectadd_Out>;
    projectList(arg: projectlist_In): Promise<projectlist_Out>;
    projectStatus(arg: projectstatus_In): Promise<projectstatus_Out>;
}
