import {In as taskadd_In} from './taskadd/in'
import {Out as taskadd_Out} from './taskadd/out'
import {In as taskarchive_In} from './taskarchive/in'
import {Out as taskarchive_Out} from './taskarchive/out'
import {In as taskcontext_In} from './taskcontext/in'
import {Out as taskcontext_Out} from './taskcontext/out'
import {In as taskdelete_In} from './taskdelete/in'
import {Out as taskdelete_Out} from './taskdelete/out'
import {In as taskhistory_In} from './taskhistory/in'
import {Out as taskhistory_Out} from './taskhistory/out'
import {In as tasklink_In} from './tasklink/in'
import {Out as tasklink_Out} from './tasklink/out'
import {In as tasklinks_In} from './tasklinks/in'
import {Out as tasklinks_Out} from './tasklinks/out'
import {In as tasklist_In} from './tasklist/in'
import {Out as tasklist_Out} from './tasklist/out'
import {In as tasklog_In} from './tasklog/in'
import {Out as tasklog_Out} from './tasklog/out'
import {In as taskmove_In} from './taskmove/in'
import {Out as taskmove_Out} from './taskmove/out'
import {In as tasknote_In} from './tasknote/in'
import {Out as tasknote_Out} from './tasknote/out'
import {In as taskprojects_In} from './taskprojects/in'
import {Out as taskprojects_Out} from './taskprojects/out'
import {In as taskread_In} from './taskread/in'
import {Out as taskread_Out} from './taskread/out'
import {In as taskreopen_In} from './taskreopen/in'
import {Out as taskreopen_Out} from './taskreopen/out'
import {In as taskshow_In} from './taskshow/in'
import {Out as taskshow_Out} from './taskshow/out'
import {In as tasktags_In} from './tasktags/in'
import {Out as tasktags_Out} from './tasktags/out'
import {In as taskunlink_In} from './taskunlink/in'
import {Out as taskunlink_Out} from './taskunlink/out'
import {In as taskupdate_In} from './taskupdate/in'
import {Out as taskupdate_Out} from './taskupdate/out'
import {In as taskupdatebulk_In} from './taskupdatebulk/in'
import {Out as taskupdatebulk_Out} from './taskupdatebulk/out'

export interface TaskService {
    taskAdd(arg: taskadd_In): Promise<taskadd_Out>;
    taskShow(arg: taskshow_In): Promise<taskshow_Out>;
    taskContext(arg: taskcontext_In): Promise<taskcontext_Out>;
    taskList(arg: tasklist_In): Promise<tasklist_Out>;
    taskProjects(arg: taskprojects_In): Promise<taskprojects_Out>;
    taskTags(arg: tasktags_In): Promise<tasktags_Out>;
    taskUpdate(arg: taskupdate_In): Promise<taskupdate_Out>;
    taskUpdateBulk(arg: taskupdatebulk_In): Promise<taskupdatebulk_Out>;
    taskDelete(arg: taskdelete_In): Promise<taskdelete_Out>;
    taskNote(arg: tasknote_In): Promise<tasknote_Out>;
    taskLog(arg: tasklog_In): Promise<tasklog_Out>;
    taskHistory(arg: taskhistory_In): Promise<taskhistory_Out>;
    taskMove(arg: taskmove_In): Promise<taskmove_Out>;
    taskArchive(arg: taskarchive_In): Promise<taskarchive_Out>;
    taskReopen(arg: taskreopen_In): Promise<taskreopen_Out>;
    taskLink(arg: tasklink_In): Promise<tasklink_Out>;
    taskUnlink(arg: taskunlink_In): Promise<taskunlink_Out>;
    taskLinks(arg: tasklinks_In): Promise<tasklinks_Out>;
    taskRead(arg: taskread_In): Promise<taskread_Out>;
}