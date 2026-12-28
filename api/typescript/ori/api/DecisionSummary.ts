import {type BaboonGeneratedLatest} from '../../BaboonSharedRuntime'
import {BaboonBinReader, BaboonBinWriter, BaboonCodecContext, BaboonDecoderFailure, BaboonEncoderFailure, BaboonInt64, BinTools, Lazy} from '../../BaboonSharedRuntime'
import {Author, Author_JsonCodec, Author_UEBACodec} from './Author'
import {OptionPreview, OptionPreview_JsonCodec, OptionPreview_UEBACodec} from './OptionPreview'
import {TaskRef, TaskRef_JsonCodec, TaskRef_UEBACodec} from './TaskRef'

export class DecisionSummary implements BaboonGeneratedLatest {
    private readonly _project: string;
    private readonly _id: string;
    private readonly _parent: string | undefined;
    private readonly _type: string;
    private readonly _title: string;
    private readonly _tags: Array<string>;
    private readonly _status: string;
    private readonly _revision: bigint;
    private readonly _archived: boolean;
    private readonly _parentTitle: string | undefined;
    private readonly _asker: Author | undefined;
    private readonly _createdAt: string | undefined;
    private readonly _root: TaskRef;
    private readonly _reason: string | undefined;
    private readonly _answeredAt: string | undefined;
    private readonly _desc: string | undefined;
    private readonly _descTruncated: boolean;
    private readonly _optionPreviews: Array<OptionPreview>;
    private readonly _optionsTotal: bigint;
    private readonly _freeResponse: boolean;
    private readonly _ancestorHistorical: boolean;
    private readonly _resolution: string | undefined;
    private readonly _answer: string | undefined;
    private readonly _answerTruncated: boolean;
    private readonly _chosenOption: bigint | undefined;
    private readonly _answerer: Author | undefined;

    constructor(project: string, id: string, parent: string | undefined, type_: string, title: string, tags: Array<string>, status: string, revision: bigint, archived: boolean, parentTitle: string | undefined, asker: Author | undefined, createdAt: string | undefined, root: TaskRef, reason: string | undefined, answeredAt: string | undefined, desc: string | undefined, descTruncated: boolean, optionPreviews: Array<OptionPreview>, optionsTotal: bigint, freeResponse: boolean, ancestorHistorical: boolean, resolution: string | undefined, answer: string | undefined, answerTruncated: boolean, chosenOption: bigint | undefined, answerer: Author | undefined) {
        this._project = project
        this._id = id
        this._parent = parent
        this._type = type_
        this._title = title
        this._tags = tags
        this._status = status
        this._revision = revision
        this._archived = archived
        this._parentTitle = parentTitle
        this._asker = asker
        this._createdAt = createdAt
        this._root = root
        this._reason = reason
        this._answeredAt = answeredAt
        this._desc = desc
        this._descTruncated = descTruncated
        this._optionPreviews = optionPreviews
        this._optionsTotal = optionsTotal
        this._freeResponse = freeResponse
        this._ancestorHistorical = ancestorHistorical
        this._resolution = resolution
        this._answer = answer
        this._answerTruncated = answerTruncated
        this._chosenOption = chosenOption
        this._answerer = answerer
    }

    public get project(): string {
        return this._project;
    }
    public get id(): string {
        return this._id;
    }
    public get parent(): string | undefined {
        return this._parent;
    }
    public get type_(): string {
        return this._type;
    }
    public get title(): string {
        return this._title;
    }
    public get tags(): Array<string> {
        return this._tags;
    }
    public get status(): string {
        return this._status;
    }
    public get revision(): bigint {
        return this._revision;
    }
    public get archived(): boolean {
        return this._archived;
    }
    public get parentTitle(): string | undefined {
        return this._parentTitle;
    }
    public get asker(): Author | undefined {
        return this._asker;
    }
    public get createdAt(): string | undefined {
        return this._createdAt;
    }
    public get root(): TaskRef {
        return this._root;
    }
    public get reason(): string | undefined {
        return this._reason;
    }
    public get answeredAt(): string | undefined {
        return this._answeredAt;
    }
    public get desc(): string | undefined {
        return this._desc;
    }
    public get descTruncated(): boolean {
        return this._descTruncated;
    }
    public get optionPreviews(): Array<OptionPreview> {
        return this._optionPreviews;
    }
    public get optionsTotal(): bigint {
        return this._optionsTotal;
    }
    public get freeResponse(): boolean {
        return this._freeResponse;
    }
    public get ancestorHistorical(): boolean {
        return this._ancestorHistorical;
    }
    public get resolution(): string | undefined {
        return this._resolution;
    }
    public get answer(): string | undefined {
        return this._answer;
    }
    public get answerTruncated(): boolean {
        return this._answerTruncated;
    }
    public get chosenOption(): bigint | undefined {
        return this._chosenOption;
    }
    public get answerer(): Author | undefined {
        return this._answerer;
    }

    public toJSON(): Record<string, unknown> {
        return {
            project: this._project,
            id: this._id,
            parent: this._parent !== undefined ? this._parent : undefined,
            type: this._type,
            title: this._title,
            tags: this._tags,
            status: this._status,
            revision: this._revision,
            archived: this._archived,
            parentTitle: this._parentTitle !== undefined ? this._parentTitle : undefined,
            asker: this._asker !== undefined ? this._asker : undefined,
            createdAt: this._createdAt !== undefined ? this._createdAt : undefined,
            root: this._root,
            reason: this._reason !== undefined ? this._reason : undefined,
            answeredAt: this._answeredAt !== undefined ? this._answeredAt : undefined,
            desc: this._desc !== undefined ? this._desc : undefined,
            descTruncated: this._descTruncated,
            optionPreviews: this._optionPreviews,
            optionsTotal: this._optionsTotal,
            freeResponse: this._freeResponse,
            ancestorHistorical: this._ancestorHistorical,
            resolution: this._resolution !== undefined ? this._resolution : undefined,
            answer: this._answer !== undefined ? this._answer : undefined,
            answerTruncated: this._answerTruncated,
            chosenOption: this._chosenOption !== undefined ? this._chosenOption : undefined,
            answerer: this._answerer !== undefined ? this._answerer : undefined
        };
    }

    public with(overrides: {project?: string; id?: string; parent?: string | undefined; type?: string; title?: string; tags?: Array<string>; status?: string; revision?: bigint; archived?: boolean; parentTitle?: string | undefined; asker?: Author | undefined; createdAt?: string | undefined; root?: TaskRef; reason?: string | undefined; answeredAt?: string | undefined; desc?: string | undefined; descTruncated?: boolean; optionPreviews?: Array<OptionPreview>; optionsTotal?: bigint; freeResponse?: boolean; ancestorHistorical?: boolean; resolution?: string | undefined; answer?: string | undefined; answerTruncated?: boolean; chosenOption?: bigint | undefined; answerer?: Author | undefined}): DecisionSummary {
        return new DecisionSummary(
            'project' in overrides ? overrides.project! : this._project,
            'id' in overrides ? overrides.id! : this._id,
            'parent' in overrides ? overrides.parent! : this._parent,
            'type' in overrides ? overrides.type! : this._type,
            'title' in overrides ? overrides.title! : this._title,
            'tags' in overrides ? overrides.tags! : this._tags,
            'status' in overrides ? overrides.status! : this._status,
            'revision' in overrides ? overrides.revision! : this._revision,
            'archived' in overrides ? overrides.archived! : this._archived,
            'parentTitle' in overrides ? overrides.parentTitle! : this._parentTitle,
            'asker' in overrides ? overrides.asker! : this._asker,
            'createdAt' in overrides ? overrides.createdAt! : this._createdAt,
            'root' in overrides ? overrides.root! : this._root,
            'reason' in overrides ? overrides.reason! : this._reason,
            'answeredAt' in overrides ? overrides.answeredAt! : this._answeredAt,
            'desc' in overrides ? overrides.desc! : this._desc,
            'descTruncated' in overrides ? overrides.descTruncated! : this._descTruncated,
            'optionPreviews' in overrides ? overrides.optionPreviews! : this._optionPreviews,
            'optionsTotal' in overrides ? overrides.optionsTotal! : this._optionsTotal,
            'freeResponse' in overrides ? overrides.freeResponse! : this._freeResponse,
            'ancestorHistorical' in overrides ? overrides.ancestorHistorical! : this._ancestorHistorical,
            'resolution' in overrides ? overrides.resolution! : this._resolution,
            'answer' in overrides ? overrides.answer! : this._answer,
            'answerTruncated' in overrides ? overrides.answerTruncated! : this._answerTruncated,
            'chosenOption' in overrides ? overrides.chosenOption! : this._chosenOption,
            'answerer' in overrides ? overrides.answerer! : this._answerer
        );
    }

    public static fromPlain(obj: {project: string; id: string; parent: string | undefined; type: string; title: string; tags: Array<string>; status: string; revision: bigint; archived: boolean; parentTitle: string | undefined; asker: Author | undefined; createdAt: string | undefined; root: TaskRef; reason: string | undefined; answeredAt: string | undefined; desc: string | undefined; descTruncated: boolean; optionPreviews: Array<OptionPreview>; optionsTotal: bigint; freeResponse: boolean; ancestorHistorical: boolean; resolution: string | undefined; answer: string | undefined; answerTruncated: boolean; chosenOption: bigint | undefined; answerer: Author | undefined}): DecisionSummary {
        return new DecisionSummary(
            obj.project,
            obj.id,
            obj.parent,
            obj.type,
            obj.title,
            obj.tags,
            obj.status,
            obj.revision,
            obj.archived,
            obj.parentTitle,
            obj.asker,
            obj.createdAt,
            obj.root,
            obj.reason,
            obj.answeredAt,
            obj.desc,
            obj.descTruncated,
            obj.optionPreviews,
            obj.optionsTotal,
            obj.freeResponse,
            obj.ancestorHistorical,
            obj.resolution,
            obj.answer,
            obj.answerTruncated,
            obj.chosenOption,
            obj.answerer
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DecisionSummary.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DecisionSummary.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DecisionSummary'
    public baboonTypeIdentifier() {
        return DecisionSummary.BaboonTypeIdentifier
    }
    public static readonly BaboonSameInVersions = ["1.0.0"]
    public baboonSameInVersions() {
        return DecisionSummary.BaboonSameInVersions
    }
    public static readonly BaboonForwardReadable: { readonly [version: string]: string } = { "1.0.0": "identical" }
    public baboonForwardReadable() {
        return DecisionSummary.BaboonForwardReadable
    }
    public static readonly BaboonMinReaderVersions: { readonly [tier: string]: string } = { "json-additive": "1.0.0", "prefix-compact": "1.0.0", "prefix-any-mode": "1.0.0", "identical": "1.0.0" }
    public baboonMinReaderVersions() {
        return DecisionSummary.BaboonMinReaderVersions
    }
    public static jsonCodec(): DecisionSummary_JsonCodec {
        return DecisionSummary_JsonCodec.instance
    }
    public static binCodec(): DecisionSummary_UEBACodec {
        return DecisionSummary_UEBACodec.instance
    }
}

export class DecisionSummary_JsonCodec {
    public encode(ctx: BaboonCodecContext, value: DecisionSummary): unknown {
        if (this !== DecisionSummary_JsonCodec.lazyInstance.value) {
          return DecisionSummary_JsonCodec.lazyInstance.value.encode(ctx, value)
        }
    
        return {
            "project": value.project,
            "id": value.id,
            "parent": value.parent === undefined ? null : value.parent,
            "type": value.type_,
            "title": value.title,
            "tags": Array.from(value.tags),
            "status": value.status,
            "revision": value.revision.toString(),
            "archived": value.archived,
            "parentTitle": value.parentTitle === undefined ? null : value.parentTitle,
            "asker": value.asker === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.asker),
            "createdAt": value.createdAt === undefined ? null : value.createdAt,
            "root": TaskRef_JsonCodec.instance.encode(BaboonCodecContext.Default, value.root),
            "reason": value.reason === undefined ? null : value.reason,
            "answeredAt": value.answeredAt === undefined ? null : value.answeredAt,
            "desc": value.desc === undefined ? null : value.desc,
            "descTruncated": value.descTruncated,
            "optionPreviews": Array.from(value.optionPreviews).map(item => OptionPreview_JsonCodec.instance.encode(BaboonCodecContext.Default, item)),
            "optionsTotal": value.optionsTotal.toString(),
            "freeResponse": value.freeResponse,
            "ancestorHistorical": value.ancestorHistorical,
            "resolution": value.resolution === undefined ? null : value.resolution,
            "answer": value.answer === undefined ? null : value.answer,
            "answerTruncated": value.answerTruncated,
            "chosenOption": value.chosenOption === undefined ? null : value.chosenOption.toString(),
            "answerer": value.answerer === undefined ? null : Author_JsonCodec.instance.encode(BaboonCodecContext.Default, value.answerer),
        }
    }
    public decode(ctx: BaboonCodecContext, json: unknown): DecisionSummary {
        if (this !== DecisionSummary_JsonCodec .lazyInstance.value) {
            return DecisionSummary_JsonCodec.lazyInstance.value.decode(ctx, json)
        }
    
        const obj = json as Record<string, unknown>;
        return new DecisionSummary (
            obj["project"] as string,
            obj["id"] as string,
            obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] === undefined || obj["parent"] === null ? undefined : obj["parent"] as string,
            obj["type"] as string,
            obj["title"] as string,
            (obj["tags"] as unknown[]).map(item => item as string),
            obj["status"] as string,
            BaboonInt64.read(obj["revision"], "i64/u64"),
            obj["archived"] as boolean,
            obj["parentTitle"] === undefined || obj["parentTitle"] === null ? undefined : obj["parentTitle"] === undefined || obj["parentTitle"] === null ? undefined : obj["parentTitle"] as string,
            obj["asker"] === undefined || obj["asker"] === null ? undefined : obj["asker"] === undefined || obj["asker"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["asker"]),
            obj["createdAt"] === undefined || obj["createdAt"] === null ? undefined : obj["createdAt"] === undefined || obj["createdAt"] === null ? undefined : obj["createdAt"] as string,
            TaskRef_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["root"]),
            obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] === undefined || obj["reason"] === null ? undefined : obj["reason"] as string,
            obj["answeredAt"] === undefined || obj["answeredAt"] === null ? undefined : obj["answeredAt"] === undefined || obj["answeredAt"] === null ? undefined : obj["answeredAt"] as string,
            obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] === undefined || obj["desc"] === null ? undefined : obj["desc"] as string,
            obj["descTruncated"] as boolean,
            (obj["optionPreviews"] as unknown[]).map(item => OptionPreview_JsonCodec.instance.decode(BaboonCodecContext.Default, item)),
            BaboonInt64.read(obj["optionsTotal"], "i64/u64"),
            obj["freeResponse"] as boolean,
            obj["ancestorHistorical"] as boolean,
            obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] === undefined || obj["resolution"] === null ? undefined : obj["resolution"] as string,
            obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] === undefined || obj["answer"] === null ? undefined : obj["answer"] as string,
            obj["answerTruncated"] as boolean,
            obj["chosenOption"] === undefined || obj["chosenOption"] === null ? undefined : obj["chosenOption"] === undefined || obj["chosenOption"] === null ? undefined : BaboonInt64.read(obj["chosenOption"], "i64/u64"),
            obj["answerer"] === undefined || obj["answerer"] === null ? undefined : obj["answerer"] === undefined || obj["answerer"] === null ? undefined : Author_JsonCodec.instance.decode(BaboonCodecContext.Default, obj["answerer"]),
        )
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DecisionSummary_JsonCodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DecisionSummary_JsonCodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DecisionSummary'
    public baboonTypeIdentifier() {
        return DecisionSummary_JsonCodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new DecisionSummary_JsonCodec())
    public static get instance(): DecisionSummary_JsonCodec {
        return DecisionSummary_JsonCodec.lazyInstance.value
    }
}

export class DecisionSummary_UEBACodec {
    public encode(ctx: BaboonCodecContext, value: DecisionSummary, writer: BaboonBinWriter): void {
        if (this !== DecisionSummary_UEBACodec.lazyInstance.value) {
            DecisionSummary_UEBACodec.lazyInstance.value.encode(ctx, value, writer); return;
        }
    
        if (ctx.useIndices) {
            BinTools.writeByte(writer, 0x01);
            const buffer = new BaboonBinWriter();
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.project);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.id);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parent === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parent);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.type_);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.title);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.tags).length);
            for (const item of value.tags) {
                BinTools.writeString(buffer, item);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeString(buffer, value.status);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.revision);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.archived);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.parentTitle === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.parentTitle);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.asker === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.asker, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.createdAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.createdAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                TaskRef_UEBACodec.instance.encode(ctx, value.root, buffer);
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.reason === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.reason);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answeredAt === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answeredAt);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.desc === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.desc);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.descTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                BinTools.writeI32(buffer, Array.from(value.optionPreviews).length);
            for (const item of value.optionPreviews) {
                OptionPreview_UEBACodec.instance.encode(ctx, item, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeI64(buffer, value.optionsTotal);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 8)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.freeResponse);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.ancestorHistorical);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.resolution === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.resolution);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeString(buffer, value.answer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                
                BinTools.writeBool(buffer, value.answerTruncated);
                const after = buffer.position();
                const length = after - before;
                if (!(length === 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.chosenOption === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                BinTools.writeI64(buffer, value.chosenOption);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!([9, 1].includes(length))) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            {
                const before = buffer.position();
                if (before > 2147483647) throw new BaboonEncoderFailure("UEBA index offset exceeds i32");
            BinTools.writeI32(writer, before);
                if (value.answerer === undefined) {
                BinTools.writeByte(buffer, 0);
            } else {
                BinTools.writeByte(buffer, 1);
                Author_UEBACodec.instance.encode(ctx, value.answerer, buffer);
            }
                const after = buffer.position();
                const length = after - before;
                if (!(length >= 1)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                if (!(length <= 2147483647)) throw new BaboonEncoderFailure("Invalid UEBA field length: " + length);
                BinTools.writeI32(writer, length);
            }
            writer.writeAll(buffer.toBytes());
        } else {
            BinTools.writeByte(writer, 0x00)
            BinTools.writeString(writer, value.project);
            BinTools.writeString(writer, value.id);
            if (value.parent === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parent);
            }
            BinTools.writeString(writer, value.type_);
            BinTools.writeString(writer, value.title);
            BinTools.writeI32(writer, Array.from(value.tags).length);
            for (const item of value.tags) {
                BinTools.writeString(writer, item);
            }
            BinTools.writeString(writer, value.status);
            BinTools.writeI64(writer, value.revision);
            BinTools.writeBool(writer, value.archived);
            if (value.parentTitle === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.parentTitle);
            }
            if (value.asker === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.asker, writer);
            }
            if (value.createdAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.createdAt);
            }
            TaskRef_UEBACodec.instance.encode(ctx, value.root, writer);
            if (value.reason === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.reason);
            }
            if (value.answeredAt === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answeredAt);
            }
            if (value.desc === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.desc);
            }
            BinTools.writeBool(writer, value.descTruncated);
            BinTools.writeI32(writer, Array.from(value.optionPreviews).length);
            for (const item of value.optionPreviews) {
                OptionPreview_UEBACodec.instance.encode(ctx, item, writer);
            }
            BinTools.writeI64(writer, value.optionsTotal);
            BinTools.writeBool(writer, value.freeResponse);
            BinTools.writeBool(writer, value.ancestorHistorical);
            if (value.resolution === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.resolution);
            }
            if (value.answer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeString(writer, value.answer);
            }
            BinTools.writeBool(writer, value.answerTruncated);
            if (value.chosenOption === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                BinTools.writeI64(writer, value.chosenOption);
            }
            if (value.answerer === undefined) {
                BinTools.writeByte(writer, 0);
            } else {
                BinTools.writeByte(writer, 1);
                Author_UEBACodec.instance.encode(ctx, value.answerer, writer);
            }
        }
    }
    
    public decode(ctx: BaboonCodecContext, reader: BaboonBinReader): DecisionSummary {
        if (this !== DecisionSummary_UEBACodec .lazyInstance.value) {
            return DecisionSummary_UEBACodec.lazyInstance.value.decode(ctx, reader)
        }
    
        const indexCount = BinTools.consumeIndex(reader, 19);
        if (ctx.useIndices && indexCount !== 19) throw new BaboonDecoderFailure("Unexpected UEBA index count: " + indexCount);
        const project = BinTools.readString(reader);
        const id = BinTools.readString(reader);
        const parent = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const type_ = BinTools.readString(reader);
        const title = BinTools.readString(reader);
        const tags = Array.from({ length: BinTools.readI32(reader) }, () => BinTools.readString(reader));
        const status = BinTools.readString(reader);
        const revision = BinTools.readI64(reader);
        const archived = BinTools.readBool(reader);
        const parentTitle = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const asker = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        const createdAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const root = TaskRef_UEBACodec.instance.decode(ctx, reader);
        const reason = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answeredAt = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const desc = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const descTruncated = BinTools.readBool(reader);
        const optionPreviews = Array.from({ length: BinTools.readI32(reader) }, () => OptionPreview_UEBACodec.instance.decode(ctx, reader));
        const optionsTotal = BinTools.readI64(reader);
        const freeResponse = BinTools.readBool(reader);
        const ancestorHistorical = BinTools.readBool(reader);
        const resolution = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answer = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readString(reader));
        const answerTruncated = BinTools.readBool(reader);
        const chosenOption = (BinTools.readByte(reader) === 0 ? undefined : BinTools.readI64(reader));
        const answerer = (BinTools.readByte(reader) === 0 ? undefined : Author_UEBACodec.instance.decode(ctx, reader));
        return new DecisionSummary(
            project,
            id,
            parent,
            type_,
            title,
            tags,
            status,
            revision,
            archived,
            parentTitle,
            asker,
            createdAt,
            root,
            reason,
            answeredAt,
            desc,
            descTruncated,
            optionPreviews,
            optionsTotal,
            freeResponse,
            ancestorHistorical,
            resolution,
            answer,
            answerTruncated,
            chosenOption,
            answerer,
        );
    }

    public static readonly BaboonDomainVersion = '1.0.0'
    public baboonDomainVersion() {
        return DecisionSummary_UEBACodec.BaboonDomainVersion
    }
    public static readonly BaboonDomainIdentifier = 'ori.api'
    public baboonDomainIdentifier() {
        return DecisionSummary_UEBACodec.BaboonDomainIdentifier
    }
    public static readonly BaboonTypeIdentifier = 'ori.api/:#DecisionSummary'
    public baboonTypeIdentifier() {
        return DecisionSummary_UEBACodec.BaboonTypeIdentifier
    }

    public static lazyInstance = new Lazy(() => new DecisionSummary_UEBACodec())
    public static get instance(): DecisionSummary_UEBACodec {
        return DecisionSummary_UEBACodec.lazyInstance.value
    }
}